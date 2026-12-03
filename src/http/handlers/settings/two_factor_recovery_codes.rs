use laravel::db;
use laravel::mail;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::two_factor_challenges::{SecondFactor, require_second_factor};
use crate::mail::{SecurityEvent, SecurityNotice, tolerate_unsent_notice};
use crate::models::User;
use crate::support::{email_restores, two_factor};

/// Replaces the recovery codes and answers with the new ones, so showing them doesn't need a second
/// code right after this one was used.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    form: ValidRequest<SecondFactor>,
) -> laravel::Result<Response> {
    if !user.has_two_factor() {
        laravel::abort!(404);
    }

    // Before the code is checked, so a refused request doesn't use it up.
    if email_restores::has_outstanding(user.id).await? {
        invalid!(code => email_restores::TWO_FACTOR_BLOCKED);
    }

    let mut user = require_second_factor(user.id, &form.code, &form.recovery_code, form.request()).await?;
    let codes = two_factor::recovery_codes();
    let language = user.locale;

    let regenerated = db::transaction(async |_| {
        User::query()
            .filter(User::id.eq(user.id))
            .lock_for_update()
            .first_or_fail()
            .await?;

        if email_restores::has_outstanding(user.id).await? {
            return Ok(false);
        }

        update!(user {
            two_factor_recovery_codes: codes.clone()
        })
        .await?;

        mail::to(&user)
            .queue(SecurityNotice::new(SecurityEvent::RecoveryCodesRegenerated, language))
            .await?;

        Ok(true)
    })
    .await;

    // Only a regeneration queues mail, so a committed transaction whose notice failed regenerated.
    if !tolerate_unsent_notice(regenerated, "recovery_codes_regenerated", user.id)?.unwrap_or(true) {
        invalid!(code => email_restores::TWO_FACTOR_BLOCKED);
    }

    Ok(Json(codes).with_header("cache-control", "no-store"))
}
