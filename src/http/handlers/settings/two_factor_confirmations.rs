use laravel::auth::RememberToken;
use laravel::db;
use laravel::inertia;
use laravel::mail;
use laravel::model::update;
use laravel::prelude::*;
use laravel::str;
use laravel::validation::{ValidRequest, invalid};

use crate::mail::{SecurityEvent, SecurityNotice, tolerate_unsent_notice};
use crate::models::User;
use crate::support::{email_restores, passkeys, two_factor};

enum Confirming {
    Confirmed,
    Rejected,
    RestorePending,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmTwoFactor {
    #[validate(required.message("error.two_factor_invalid"), max_length(32).message("error.two_factor_invalid"))]
    code: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    form: ValidRequest<ConfirmTwoFactor>,
) -> laravel::Result<Redirect> {
    let user_id = user.id;
    let language = user.locale;

    if email_restores::has_outstanding(user_id).await? {
        invalid!(code => email_restores::TWO_FACTOR_BLOCKED);
    }

    let confirmed = db::transaction(async |_| {
        let user = User::query()
            .filter(User::id.eq(user_id))
            .lock_for_update()
            .first()
            .await?;

        if email_restores::has_outstanding(user_id).await? {
            return Ok(Confirming::RestorePending);
        }

        let Some(mut user) = user.filter(|user| !user.has_two_factor()) else {
            return Ok(Confirming::Rejected);
        };

        let step = match user.two_factor_secret.as_deref() {
            Some(secret) => two_factor::verify(&two_factor::totp(secret, &user.email)?, &form.code),
            None => None,
        };

        let Some(step) = step else {
            return Ok(Confirming::Rejected);
        };

        // A new remember token ends every remember cookie issued before the second factor existed.
        update!(user {
            two_factor_confirmed_at: laravel::now(),
            two_factor_last_used_step: step,
            two_factor_recovery_codes: two_factor::recovery_codes(),
            remember_token: RememberToken::from(str::random(60)),
        })
        .await?;

        // Passkeys sign in without the new second factor, so the owner is asked to review them.
        let passkeys = passkeys::count(user.id).await?;
        mail::to(&user)
            .queue(SecurityNotice::new(
                SecurityEvent::TwoFactorEnabled { passkeys },
                language,
            ))
            .await?;

        Ok(Confirming::Confirmed)
    })
    .await;

    // Only a confirmation queues mail, so a committed transaction whose notice failed confirmed.
    match tolerate_unsent_notice(confirmed, "two_factor_enabled", user_id)?.unwrap_or(Confirming::Confirmed) {
        Confirming::Confirmed => {}
        Confirming::Rejected => invalid!(code => "error.two_factor_invalid"),
        Confirming::RestorePending => invalid!(code => email_restores::TWO_FACTOR_BLOCKED),
    }

    inertia::flash("toast", "toast.two_factor_enabled")?;

    Ok(Redirect::back())
}
