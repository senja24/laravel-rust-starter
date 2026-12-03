use laravel::auth::{Auth, Authenticated, RememberToken};
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::mail::{self, Address};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::str;
use laravel::time::Timestamp;
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::admin::users::is_last_admin;
use crate::http::handlers::registrations::NAME_REQUIRED;
use crate::http::handlers::two_factor_challenges::{TWO_FACTOR_REQUIRED, require_second_factor};
use crate::mail::{SecretUrl, SecurityEvent, SecurityNotice, mask_email, tolerate_unsent_notice};
use crate::models::{Post, Role, User};
use crate::support::{clean_person_name, email_restores, visible_text};

const EMAIL_TAKEN: &str = "validation.unique|attribute=attribute.email";
const RESTORE_PENDING: &str = "error.email_change_restore_pending";
pub const ACCOUNT_CHANGED: &str = "error.account_changed";

enum EmailChange {
    Changed,
    RestorePending,
    AccountChanged,
    FactorRequired,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(
        required.message("validation.required|attribute=:attribute"),
        max_length(255).message("validation.max_length|attribute=:attribute|max=:max"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.name",
    )]
    name: String,
    #[transform(lowercase)]
    #[validate(
        required.message("validation.required|attribute=:attribute"),
        email.message("validation.email|attribute=:attribute"),
        max_length(255).message("validation.max_length|attribute=:attribute|max=:max"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.email",
    )]
    email: String,
    #[validate(invalid = "validation.invalid|attribute=attribute.current_password")]
    current_password: Option<Password>,
    #[validate(
        max_length(32).message("validation.max_length|attribute=:attribute|max=:max"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.code",
    )]
    code: Option<String>,
    #[validate(
        max_length(64).message("validation.max_length|attribute=:attribute|max=:max"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.recovery_code",
    )]
    recovery_code: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteAccount {
    #[validate(
        required.message("validation.required|attribute=attribute.password"),
        current_password.message("error.password_incorrect"),
        invalid = "validation.invalid|attribute=attribute.password",
    )]
    password: Password,
}

pub async fn edit(Authenticated(user): Authenticated<User>) -> Page {
    inertia::render(
        "Settings/Profile",
        props! { "two_factor_enabled" => user.has_two_factor() },
    )
}

/// A new email address takes over password resets and these notices, so changing it needs the
/// password and, with two-factor on, the second factor. The password is checked before whether the
/// address is free, so only someone who knows it learns whether another account uses an address.
///
/// The old address is told, with a link that undoes the change, and every other device is logged
/// out.
pub async fn update(
    auth: Auth<User>,
    Authenticated(mut user): Authenticated<User>,
    form: ValidRequest<UpdateProfile>,
) -> laravel::Result<Redirect> {
    let Some(name) = clean_person_name(&form.name) else {
        invalid!(name => NAME_REQUIRED);
    };

    if form.email == user.email {
        user.update().name(name.as_str()).await?;
        inertia::flash("toast", "toast.profile_updated")?;

        return Ok(Redirect::back());
    }

    let password = confirm_email_change(&auth, &user, form.current_password.as_ref()).await?;

    // Checked again under the lock below; this early answer just spares the user's code.
    if email_restores::has_outstanding(user.id).await? {
        invalid!(email => RESTORE_PENDING);
    }

    if user.has_two_factor() {
        require_second_factor(user.id, &form.code, &form.recovery_code, form.request()).await?;
    }

    if email_taken(&form.email, user.id).await? {
        invalid!(email => EMAIL_TAKEN);
    }

    let old_email = user.email.clone();
    let language = user.locale;
    let validated_password = user.password.as_str().to_owned();
    let two_factor_verified = user.has_two_factor();

    let changed = db::transaction(async |_| {
        let locked = User::query()
            .filter(User::id.eq(user.id))
            .lock_for_update()
            .first_or_fail()
            .await?;

        // A restore that landed after the password was checked replaced it; this change must not
        // overwrite the address the restore just put back.
        if locked.password.as_str() != validated_password || locked.email != old_email {
            return Ok(EmailChange::AccountChanged);
        }

        // Two-factor confirmed in another request after this one was checked without a code.
        if locked.has_two_factor() && !two_factor_verified {
            return Ok(EmailChange::FactorRequired);
        }

        // One pending change at a time: a second change would otherwise issue links that release
        // or replace the address the first link still has to put back.
        if email_restores::has_outstanding(user.id).await? {
            return Ok(EmailChange::RestorePending);
        }

        user.update()
            .name(name.as_str())
            .email(form.email.as_str())
            .email_verified_at(None::<Timestamp>)
            .remember_token(RememberToken::from(str::random(60)))
            .await?;

        let restore_url = email_restores::issue(user.id, &old_email).await?;
        let event = SecurityEvent::EmailChanged {
            masked_email: mask_email(&form.email),
            restore_url: SecretUrl(restore_url),
        };

        mail::to(Address::new(&old_email).with_name(visible_text(&user.name)))
            .queue(SecurityNotice::new(event, language))
            .await?;

        // Last, because it also refreshes this session's fingerprint: rehashing the confirmed
        // password logs out every other device.
        auth.update_password(password).await?;

        Ok(EmailChange::Changed)
    })
    .await;

    // Only a completed change queues mail, so a committed transaction whose notice failed changed.
    match tolerate_unsent_notice(changed, "email_changed", user.id) {
        Err(error) if db::is_unique_violation(&error) => invalid!(email => EMAIL_TAKEN),
        Err(error) => return Err(error),
        Ok(Some(EmailChange::RestorePending)) => invalid!(email => RESTORE_PENDING),
        Ok(Some(EmailChange::AccountChanged)) => invalid!(current_password => ACCOUNT_CHANGED),
        Ok(Some(EmailChange::FactorRequired)) => invalid!(code => TWO_FACTOR_REQUIRED),
        Ok(Some(EmailChange::Changed) | None) => {}
    }

    inertia::flash("toast", "toast.profile_updated")?;

    Ok(Redirect::back())
}

async fn email_taken(email: &str, user_id: i64) -> laravel::Result<bool> {
    let used = User::query()
        .filter(User::email.eq(email))
        .filter(User::id.ne(user_id))
        .exists()
        .await?;

    Ok(used || email_restores::is_held(email, Some(user_id)).await?)
}

pub async fn destroy(
    auth: Auth<User>,
    inertia: Inertia,
    Authenticated(user): Authenticated<User>,
    Valid(_form): Valid<DeleteAccount>,
) -> laravel::Result<Redirect> {
    let blocked = db::transaction(async |_| {
        let last_admin = is_last_admin().await?;
        let user = User::find_or_fail(user.id).await?;

        if user.role == Role::Admin && last_admin {
            return Ok(Some("toast.last_admin"));
        }

        if Post::query().filter(Post::user_id.eq(user.id)).exists().await? {
            return Ok(Some("toast.user_has_posts"));
        }

        user.delete().await?;

        Ok(None)
    })
    .await?;

    if let Some(toast) = blocked {
        inertia::flash("toast", toast)?;

        return Ok(Redirect::back());
    }

    auth.logout().await?;

    inertia.clear_history();

    inertia::flash("toast", "toast.account_deleted")?;

    Ok(Redirect::to("/"))
}

async fn confirm_email_change<'a>(
    auth: &Auth<User>,
    user: &User,
    password: Option<&'a Password>,
) -> laravel::Result<&'a Password> {
    let limit = Limit::per_minute(5);
    let key = format!("profile-email:{}", user.id);

    if rate_limit::check(&key, limit).await?.is_err() {
        invalid!(current_password => "error.too_many_attempts");
    }

    let confirmed = match password {
        Some(password) if auth.validate(&user.email, password).await?.is_some() => password,
        _ => {
            rate_limit::hit(&key, limit).await?;
            invalid!(current_password => "error.password_incorrect");
        }
    };

    rate_limit::clear(&key).await?;

    Ok(confirmed)
}
