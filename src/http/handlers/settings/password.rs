use laravel::auth::Auth;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia;
use laravel::mail;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::settings::profile::ACCOUNT_CHANGED;
use crate::mail::{SecurityEvent, SecurityNotice, tolerate_unsent_notice};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(
        required.message("validation.required|attribute=attribute.current_password"),
        current_password.message("error.password_incorrect"),
        invalid = "validation.invalid|attribute=attribute.current_password",
    )]
    current_password: Password,
    #[validate(
        required.message("validation.required|attribute=attribute.password"),
        password(min = 8).message("validation.password|attribute=attribute.password|min=:min"),
        confirmed.message("validation.confirmed|attribute=attribute.password"),
        invalid = "validation.invalid|attribute=attribute.password",
    )]
    password: Password,
}

pub async fn update(
    auth: Auth<User>,
    Authenticated(user): Authenticated<User>,
    form: ValidRequest<UpdatePassword>,
) -> laravel::Result<Redirect> {
    let language = user.locale;

    // The password goes last: it also refreshes this session's fingerprint, which a rollback after
    // it would leave out of step with the stored hash.
    let validated_password = user.password.as_str().to_owned();

    let changed = db::transaction(async |_| {
        let locked = User::query()
            .filter(User::id.eq(user.id))
            .lock_for_update()
            .first_or_fail()
            .await?;

        // The current password was checked against this hash; a restore or another change since
        // then replaced it, and this request must not undo that.
        if locked.password.as_str() != validated_password {
            return Ok(false);
        }

        mail::to(&user)
            .queue(SecurityNotice::new(SecurityEvent::PasswordChanged, language))
            .await?;

        auth.update_password(&form.password).await?;

        Ok(true)
    })
    .await;

    // Only a change queues mail, so a committed transaction whose notice failed changed.
    if !tolerate_unsent_notice(changed, "password_changed", user.id)?.unwrap_or(true) {
        invalid!(current_password => ACCOUNT_CHANGED);
    }

    inertia::flash("toast", "toast.password_updated")?;

    Ok(Redirect::back())
}
