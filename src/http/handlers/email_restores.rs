use laravel::auth::RememberToken;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::mail::Address;
use laravel::model::update;
use laravel::prelude::*;
use laravel::str;

use crate::mail::{SecurityEvent, SecurityNotice, mask_email, queue_notice_best_effort, tolerate_unsent_notice};
use crate::models::{Passkey, User};
use crate::support::email_restores;

/// Asks before restoring, so a mail scanner that opens the link doesn't use it up.
pub async fn show(Params(token): Params<String>) -> laravel::Result<Page> {
    let valid = email_restores::find(&token).await?.is_some();

    Ok(inertia::render("Auth/RestoreEmail", props! { "valid" => valid }))
}

/// Puts the previous address back and locks everyone out: whoever changed the email knew the
/// password, so the password is replaced with a random one and the owner chooses a new one through
/// "Forgot password". The remember token is rotated and passkeys, which the attacker may have
/// added, are removed. Nobody is logged in.
///
/// The link is used up inside the transaction, so a failure part-way gives it back to the owner.
pub async fn store(Params(token): Params<String>) -> laravel::Result<Redirect> {
    let Some(pending) = email_restores::find(&token).await? else {
        return Ok(Redirect::to("/login").with("status", "error.email_restore_invalid"));
    };

    let restored = db::transaction(async |_| {
        let Some(restore) = email_restores::consume(&token).await? else {
            return Ok(None);
        };

        let user = User::query()
            .filter(User::id.eq(restore.user_id))
            .lock_for_update()
            .first()
            .await?;

        let Some(mut user) = user else {
            return Ok(None);
        };

        let taken = User::query()
            .filter(User::email.eq(&restore.old_email))
            .filter(User::id.ne(user.id))
            .exists()
            .await?;

        if taken {
            tracing::warn!(user.id = user.id, "Email restore found its address taken");
            email_restores::abandon(&restore).await?;

            return Ok(None);
        }

        let replaced_email = user.email.clone();

        update!(user {
            email: restore.old_email.as_str(),
            email_verified_at: laravel::now(),
            password: str::random(64),
            remember_token: RememberToken::from(str::random(60)),
        })
        .await?;

        Passkey::query().filter(Passkey::user_id.eq(user.id)).delete().await?;
        email_restores::revoke_from(&restore).await?;

        // Best effort, like the reset's notice: telling the owner must never undo the recovery.
        let restored = SecurityEvent::EmailRestored {
            masked_email: mask_email(&replaced_email),
        };
        queue_notice_best_effort((&user).into(), SecurityNotice::new(restored, user.locale), user.id).await;

        if replaced_email != restore.old_email {
            let elsewhere = SecurityEvent::EmailRestoredElsewhere {
                masked_email: mask_email(&restore.old_email),
            };
            queue_notice_best_effort(
                Address::new(&replaced_email),
                SecurityNotice::new(elsewhere, user.locale),
                user.id,
            )
            .await;
        }

        Ok(Some(user.id))
    })
    .await;

    // Only a restore queues mail, so a committed transaction whose notice failed restored.
    let restored =
        tolerate_unsent_notice(restored, "email_restored", pending.user_id)?.unwrap_or(Some(pending.user_id));

    let Some(user_id) = restored else {
        return Ok(Redirect::to("/login").with("status", "error.email_restore_invalid"));
    };

    tracing::info!(user.id = user_id, "Email address restored");

    Ok(Redirect::to("/login").with("status", "status.email_restored"))
}
