use laravel::auth::Passwords;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::mail::{SecurityEvent, SecurityNotice, queue_notice_best_effort, tolerate_unsent_notice};
use crate::models::{Passkey, User};

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(
        required.message("validation.required|attribute=:attribute"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.token",
    )]
    token: String,
    #[transform(lowercase)]
    #[validate(
        required.message("validation.required|attribute=:attribute"),
        email.message("validation.email|attribute=:attribute"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.email",
    )]
    email: String,
    #[validate(
        required.message("validation.required|attribute=attribute.password"),
        password(min = 8).message("validation.password|attribute=attribute.password|min=:min"),
        confirmed.message("validation.confirmed|attribute=attribute.password"),
        invalid = "validation.invalid|attribute=attribute.password",
    )]
    password: Password,
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

#[laravel::auth::page(reset_password)]
pub async fn create(
    passwords: Passwords<User>,
    Params(token): Params<String>,
    Query(ResetLink { email }): Query<ResetLink>,
) -> laravel::Result<Page> {
    let expired = passwords.validate(&email, &token).await?.is_none();

    Ok(inertia::render(
        "Auth/ResetPassword",
        props! { "token" => token, "email" => email, "expired" => expired },
    ))
}

/// A reset also removes every passkey: whoever took over the account may have added one, and a
/// passkey would otherwise keep signing them in, without the second factor, after the reset. The
/// owner is told either way; that notice is best effort, so it can never block the recovery.
pub async fn store(passwords: Passwords<User>, form: ValidRequest<ResetPassword>) -> laravel::Result<Redirect> {
    let Some(owner) = passwords.validate(&form.email, &form.token).await? else {
        invalid!(email => "error.reset_token_invalid");
    };

    let kind = SecurityEvent::PasswordReset {
        removed_passkeys: Vec::new(),
    }
    .kind();

    let reset = db::transaction(async |_| {
        let user = passwords.reset(&form.email, &form.token, &form.password).await?;

        let removed_passkeys = Passkey::query()
            .filter(Passkey::user_id.eq(user.id))
            .order_by(Passkey::id.asc())
            .pluck(Passkey::name)
            .await?;

        if !removed_passkeys.is_empty() {
            Passkey::query().filter(Passkey::user_id.eq(user.id)).delete().await?;

            tracing::info!(
                user.id = user.id,
                count = removed_passkeys.len(),
                "Passkeys removed by a password reset"
            );
        }

        let notice = SecurityNotice::new(SecurityEvent::PasswordReset { removed_passkeys }, user.locale);
        queue_notice_best_effort((&user).into(), notice, user.id).await;

        Ok(())
    })
    .await;

    tolerate_unsent_notice(reset, kind, owner.id)?;

    Ok(Redirect::to("/login").with("status", "status.password_reset"))
}
