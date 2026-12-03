use laravel::auth::{Passwords, RememberToken};
use laravel::cache;
use laravel::config::session::Driver;
use laravel::db::{self, col};
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::str;
use laravel::time::Timestamp;
use laravel::time::ToSpan;
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::admin::users::locked_admin_ids;
use crate::http::handlers::password_reset_links::send_fresh_reset_link;
use crate::http::handlers::two_factor_challenges::{SecondFactor, filled, require_second_factor};
use crate::mail::{SecurityEvent, SecurityNotice, queue_notice_best_effort, tolerate_unsent_notice};
use crate::models::{Passkey, Role, User, UserPolicy};
use crate::support::{email_restores, passkeys, visible_text};

const NOTHING_TO_RESET: &str = "error.two_factor_reset_nothing";
const ACTOR_NEEDS_TWO_FACTOR: &str = "error.two_factor_reset_actor_needs_two_factor";
const RESTORE_PENDING: &str = "error.two_factor_reset_restore_pending";
const DAILY_CAP: &str = "error.two_factor_reset_cap";
const CAP_UNAVAILABLE: &str = "error.two_factor_reset_cap_unavailable";
const RESETS_PER_DAY: i64 = 10;

enum Outcome {
    Reset {
        email: String,
        passkeys: u64,
        sessions: u64,
    },
    NothingToReset,
    RestorePending,
    ActorNotAdmin,
}

enum Cap {
    Taken,
    Reached,
    Unavailable,
}

/// Resets another user's two-factor and passkeys, for someone locked out by a lost phone or an
/// authenticator an attacker enrolled; a password reset and an email restore deliberately leave
/// both in place. The admin confirms who is asking out of band before doing this.
///
/// Only an admin who signs in with an authenticator app may do it, and they always prove it with
/// their current code, through the shared check with its replay protection and throttle budget;
/// the route also needs a recently confirmed password, and each admin has a daily cap. Whoever
/// enrolled the user's authenticator may also know the password, so it is replaced with a random
/// one, which signs the user out on every device whatever the session driver, and the user gets
/// the normal reset link to choose a new one. The email address stays as it is.
pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    user: User,
    passwords: Passwords<User>,
    form: ValidRequest<SecondFactor>,
) -> laravel::Result<Redirect> {
    let ip = form.request().ip().to_string();

    if let Err(error) = actor.authorize(UserPolicy::reset_two_factor, &user).await {
        refused(&actor, &user, &ip, "not allowed");
        return Err(error);
    }

    if !actor.has_two_factor() {
        refused(&actor, &user, &ip, "acting admin has no two-factor");
        invalid!(two_factor => ACTOR_NEEDS_TWO_FACTOR);
    }

    if !has_something_to_reset(&user).await? {
        refused(&actor, &user, &ip, "nothing to reset");
        invalid!(two_factor => NOTHING_TO_RESET);
    }

    if email_restores::has_outstanding(user.id).await? {
        refused(&actor, &user, &ip, "email restore pending");
        invalid!(two_factor => RESTORE_PENDING);
    }

    let cap_key = cap_key(actor.id);

    match take_cap(&cap_key).await {
        Cap::Taken => {}
        Cap::Reached => {
            refused(&actor, &user, &ip, "daily cap reached");
            invalid!(two_factor => DAILY_CAP);
        }
        Cap::Unavailable => {
            refused(&actor, &user, &ip, "daily cap counter unavailable");
            invalid!(two_factor => CAP_UNAVAILABLE);
        }
    }

    // Before the transaction: the factor's throttle counters live in the database cache, and a
    // rejected code must not roll its own count back.
    if let Err(error) = require_second_factor(actor.id, &form.code, &form.recovery_code, form.request()).await {
        give_back_cap(&cap_key).await;
        refused(&actor, &user, &ip, "second factor rejected");
        return Err(error);
    }

    let step_up = if filled(&form.code).is_some() {
        "code"
    } else {
        "recovery_code"
    };

    let outcome = db::transaction(async |_| {
        // The actor may have been demoted since their request was authorized.
        if !locked_admin_ids().await?.contains(&actor.id) {
            return Ok(Outcome::ActorNotAdmin);
        }

        let target = User::query()
            .filter(User::id.eq(user.id))
            .lock_for_update()
            .first()
            .await?;

        let Some(mut target) = target else {
            return Ok(Outcome::NothingToReset);
        };

        if !has_something_to_reset(&target).await? {
            return Ok(Outcome::NothingToReset);
        }

        if email_restores::has_outstanding(target.id).await? {
            return Ok(Outcome::RestorePending);
        }

        update!(target {
            password: str::random(64),
            two_factor_secret: None::<String>,
            two_factor_recovery_codes: None::<Vec<String>>,
            two_factor_confirmed_at: None::<Timestamp>,
            two_factor_last_used_step: None::<i64>,
            remember_token: RememberToken::from(str::random(60)),
        })
        .await?;

        let passkeys = Passkey::query().filter(Passkey::user_id.eq(target.id)).delete().await?;
        let sessions = delete_sessions(target.id).await?;
        notify(&actor, &target).await;

        Ok(Outcome::Reset {
            email: target.email.clone(),
            passkeys,
            sessions,
        })
    })
    .await;

    // Only a reset queues mail, so a committed transaction whose notice failed reset; its counts are
    // lost then, and the user's current address is read again for the link.
    let outcome = match tolerate_unsent_notice(outcome, "two_factor_reset_by_admin", user.id) {
        Ok(outcome) => outcome,
        Err(error) => {
            give_back_cap(&cap_key).await;
            return Err(error);
        }
    };
    let (email, passkeys, sessions) = match outcome {
        Some(Outcome::Reset {
            email,
            passkeys,
            sessions,
        }) => (email, Some(passkeys), Some(sessions)),
        None => (User::find_or_fail(user.id).await?.email, None, None),
        Some(Outcome::NothingToReset) => {
            give_back_cap(&cap_key).await;
            refused(&actor, &user, &ip, "nothing to reset");
            invalid!(two_factor => NOTHING_TO_RESET);
        }
        Some(Outcome::RestorePending) => {
            give_back_cap(&cap_key).await;
            refused(&actor, &user, &ip, "email restore pending");
            invalid!(two_factor => RESTORE_PENDING);
        }
        Some(Outcome::ActorNotAdmin) => {
            give_back_cap(&cap_key).await;
            refused(&actor, &user, &ip, "acting user is no longer an admin");
            laravel::abort!(403);
        }
    };

    // After the commit and best effort: without it the user still has "Forgot password".
    if send_fresh_reset_link(&passwords, user.id, &email).await.is_err() {
        tracing::error!(
            user.id = user.id,
            "Password reset link after a two-factor reset could not be queued"
        );
    }

    tracing::info!(
        admin.id = actor.id,
        user.id = user.id,
        user.role = ?user.role,
        ip = %ip,
        step_up,
        passkeys_removed = ?passkeys,
        sessions_removed = ?sessions,
        action = "two_factor_reset",
        "Administrator reset a user's two-factor authentication, passkeys and password"
    );

    inertia::flash("toast", "toast.two_factor_reset")?;

    Ok(Redirect::back())
}

/// The counter of the admin's resets for the current UTC day. Compute it once per request, so the
/// reset is given back to the same day it was taken from.
pub fn cap_key(admin_id: i64) -> String {
    format!("admin-2fa-reset:{admin_id}:{}", laravel::now().format("%Y-%m-%d"))
}

/// Takes one of the admin's daily resets before the reset runs, so parallel requests can't both
/// use the last one. Fails closed: a counter that can't be written refuses the reset. The window is
/// the UTC day; the entry outlives it a little and then expires.
async fn take_cap(key: &str) -> Cap {
    match cache::increment_or_add(key, 1, 2.days()).await {
        Ok(count) if count <= RESETS_PER_DAY => Cap::Taken,
        Ok(_) => {
            give_back_cap(key).await;
            Cap::Reached
        }
        Err(_) => Cap::Unavailable,
    }
}

/// Returns a reset taken by `take_cap` when the reset didn't happen.
async fn give_back_cap(key: &str) {
    if cache::increment(key, -1).await.is_err() {
        tracing::error!(key, "A two-factor reset could not be given back to the daily cap");
    }
}

fn refused(actor: &User, user: &User, ip: &str, reason: &str) {
    tracing::warn!(
        admin.id = actor.id,
        user.id = user.id,
        ip = %ip,
        reason,
        action = "two_factor_reset",
        "Two-factor reset refused"
    );
}

async fn has_something_to_reset(user: &User) -> laravel::Result<bool> {
    Ok(user.has_two_factor() || passkeys::count(user.id).await? > 0)
}

/// Deletes the user's stored sessions, which also drops a passkey registration they had started,
/// since its challenge lives in the session. The new password already logs out every session on any
/// driver; this removes the rows too, where the driver keeps them in the database.
async fn delete_sessions(user_id: i64) -> laravel::Result<u64> {
    let session = &laravel::config().session;

    if session.driver != Driver::Database {
        return Ok(0);
    }

    let sessions = match &session.connection {
        Some(name) => db::connection(name)?.table(session.table.as_str()),
        None => db::table(session.table.as_str()),
    };

    sessions.filter(col("user_id").eq(user_id)).delete().await
}

/// The user, in their language, and every admin including the one who acted, each in theirs. Best
/// effort throughout, so nothing here can undo giving a locked-out user their account back.
async fn notify(actor: &User, target: &User) {
    let notice = SecurityNotice::new(SecurityEvent::TwoFactorResetByAdmin, target.locale);
    queue_notice_best_effort(target.into(), notice, target.id).await;

    let event = SecurityEvent::TwoFactorResetForAdmins {
        actor: describe(actor),
        target: describe(target),
    };

    notify_admins(event, target.id).await;
}

/// Queues `event` to every admin except `skip`, who gets their own notice. Best effort.
pub async fn notify_admins(event: SecurityEvent, skip: i64) {
    let admins = User::query()
        .filter(User::role.eq(Role::Admin))
        .filter(User::id.ne(skip))
        .get()
        .await;

    let Ok(admins) = admins else {
        tracing::error!(event = event.kind(), "Admins could not be loaded for a security notice");
        return;
    };

    for admin in admins {
        let notice = SecurityNotice::new(event.clone(), admin.locale);
        queue_notice_best_effort((&admin).into(), notice, admin.id).await;
    }
}

/// A user as notices name them: their name, stripped of characters that could disguise it, and
/// their email address.
pub fn describe(user: &User) -> String {
    format!("{} ({})", visible_text(&user.name), user.email)
}
