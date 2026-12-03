use laravel::db;
use laravel::inertia;
use laravel::mail;
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::two_factor_challenges::{SecondFactor, TWO_FACTOR_REQUIRED, require_second_factor};
use crate::mail::{SecurityEvent, SecurityNotice, tolerate_unsent_notice};
use crate::models::User;
use crate::support::{email_restores, two_factor};

/// Starts (or restarts) a pending setup. An enabled account must be disabled first, so a
/// hijacked session can't silently swap the secret.
pub async fn store(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let user_id = user.id;

    if email_restores::has_outstanding(user_id).await? {
        invalid!(two_factor => email_restores::TWO_FACTOR_BLOCKED);
    }

    let started = db::transaction(async |_| {
        let user = User::query()
            .filter(User::id.eq(user_id))
            .lock_for_update()
            .first()
            .await?;

        if email_restores::has_outstanding(user_id).await? {
            return Ok(false);
        }

        if let Some(mut user) = user.filter(|user| !user.has_two_factor()) {
            update!(user {
                two_factor_secret: two_factor::generate_secret()
            })
            .await?;
        }

        Ok(true)
    })
    .await?;

    if !started {
        invalid!(two_factor => email_restores::TWO_FACTOR_BLOCKED);
    }

    Ok(Redirect::back())
}

enum Disabling {
    Disabled,
    Cancelled,
    Unchanged,
    FactorRequired,
}

/// Disabling an enabled account also needs the second factor, which a hijacked session that knows
/// only the password doesn't have. Cancelling a pending setup doesn't.
///
/// The factor is checked before the transaction: its throttle counters live in the database cache,
/// so checking inside a transaction that a wrong code rolls back would also undo the count. The
/// locked row is then checked again, so a setup confirmed in the meantime can't be disabled
/// without a code.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    form: ValidRequest<SecondFactor>,
) -> laravel::Result<Redirect> {
    let user_id = user.id;
    let verified = user.has_two_factor();

    if verified {
        require_second_factor(user_id, &form.code, &form.recovery_code, form.request()).await?;
    }

    let language = user.locale;
    let event = SecurityEvent::TwoFactorDisabled;
    let kind = event.kind();

    let disabling = db::transaction(async |_| {
        let user = User::query()
            .filter(User::id.eq(user_id))
            .lock_for_update()
            .first()
            .await?;

        let Some(mut user) = user.filter(|user| user.two_factor_secret.is_some()) else {
            return Ok(Disabling::Unchanged);
        };

        let was_enabled = user.has_two_factor();

        if was_enabled && !verified {
            return Ok(Disabling::FactorRequired);
        }

        update!(user {
            two_factor_secret: None::<String>,
            two_factor_recovery_codes: None::<Vec<String>>,
            two_factor_confirmed_at: None::<Timestamp>,
            two_factor_last_used_step: None::<i64>,
        })
        .await?;

        if !was_enabled {
            return Ok(Disabling::Cancelled);
        }

        mail::to(&user).queue(SecurityNotice::new(event, language)).await?;

        Ok(Disabling::Disabled)
    })
    .await;

    // Only a disable queues mail, so a committed transaction whose notice failed was a disable.
    match tolerate_unsent_notice(disabling, kind, user_id)?.unwrap_or(Disabling::Disabled) {
        Disabling::FactorRequired => invalid!(code => TWO_FACTOR_REQUIRED),
        Disabling::Disabled | Disabling::Cancelled => inertia::flash("toast", "toast.two_factor_disabled")?,
        Disabling::Unchanged => {}
    }

    Ok(Redirect::back())
}
