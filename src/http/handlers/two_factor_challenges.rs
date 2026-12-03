use laravel::auth::Auth;
use laravel::cache;
use laravel::db;
use laravel::inertia::{self, props};
use laravel::mail;
use laravel::model::update;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use laravel::validation::{ValidRequest, invalid};
use serde::{Deserialize, Serialize};

use crate::http::handlers::sessions;
use crate::http::middleware::password_confirmed::CONFIRMED_AT;
use crate::mail::{SecurityEvent, SecurityNotice};
use crate::models::User;
use crate::support::now_seconds;
use crate::support::two_factor;

pub const PENDING_LOGIN: &str = "login.pending";
pub const PENDING_LOGIN_TTL: i64 = 300;
const MAX_ATTEMPTS: u32 = 5;
const EXPIRED: &str = "error.two_factor_expired";
pub const TWO_FACTOR_REQUIRED: &str = "error.two_factor_required";
const FAILURE_NOTICE_THRESHOLD: i64 = 5;

/// A password-verified login waiting for its second factor. It is plain session data, so
/// `Authenticate` ignores it and it grants nothing until the challenge logs the user in.
#[derive(Serialize, Deserialize)]
pub struct PendingLogin {
    pub user_id: i64,
    pub remember: bool,
    pub expires_at: i64,
    pub attempts: u32,
}

#[laravel::input]
#[validate(anyone)]
pub struct TwoFactorChallenge {
    #[validate(max_length(32).message("error.two_factor_invalid"))]
    code: Option<String>,
    #[validate(max_length(64).message("error.recovery_code_invalid"))]
    recovery_code: Option<String>,
}

#[derive(Clone, Copy)]
pub enum Answer<'a> {
    Code(&'a str),
    RecoveryCode(&'a str),
}

enum Outcome {
    Accepted(Box<User>),
    Rejected,
    Unavailable,
}

pub async fn create(session: Session) -> Response {
    let had_pending = session.has(PENDING_LOGIN);

    match live_pending_login(&session) {
        Some(_) => inertia::render("Auth/TwoFactorChallenge", props! {}).into_response(),
        None if had_pending => Redirect::to("/login").with("status", EXPIRED).into_response(),
        None => Redirect::to("/login").into_response(),
    }
}

pub async fn store(
    auth: Auth<User>,
    session: Session,
    form: ValidRequest<TwoFactorChallenge>,
) -> laravel::Result<Redirect> {
    let Some(mut pending) = live_pending_login(&session) else {
        return Ok(Redirect::to("/login").with("status", EXPIRED));
    };

    let answer = match (filled(&form.code), filled(&form.recovery_code)) {
        (Some(code), None) => Answer::Code(code),
        (None, Some(code)) => Answer::RecoveryCode(code),
        _ => invalid!(code => "error.two_factor_invalid"),
    };

    let ip_key = format!("2fa:{}|{}", pending.user_id, form.request().ip());
    let user_key = format!("2fa-user:{}", pending.user_id);
    let ip_limit = Limit::per_minute(5);
    let user_limit = Limit::per_hour(20);

    // Counted before verifying, so parallel requests can't all pass a check made before any hit...
    if rate_limit::attempt(&ip_key, ip_limit).await?.is_err()
        || rate_limit::attempt(&user_key, user_limit).await?.is_err()
    {
        match answer {
            Answer::Code(_) => invalid!(code => "error.too_many_attempts"),
            Answer::RecoveryCode(_) => invalid!(recovery_code => "error.too_many_attempts"),
        }
    }

    let user_id = pending.user_id;
    let outcome = db::transaction(async |_| {
        let user = User::query()
            .filter(User::id.eq(user_id))
            .lock_for_update()
            .first()
            .await?;

        let Some(mut user) = user.filter(User::has_two_factor) else {
            return Ok(Outcome::Unavailable);
        };

        let accepted = match answer {
            Answer::Code(code) => accept_code(&mut user, code).await?,
            Answer::RecoveryCode(code) => accept_recovery_code(&mut user, code).await?,
        };

        Ok(if accepted {
            Outcome::Accepted(Box::new(user))
        } else {
            Outcome::Rejected
        })
    })
    .await?;

    let user = match outcome {
        Outcome::Accepted(user) => *user,
        Outcome::Unavailable => {
            session.forget(PENDING_LOGIN);

            return Ok(Redirect::to("/login").with("status", EXPIRED));
        }
        Outcome::Rejected => {
            record_second_factor_failure(user_id).await;
            pending.attempts += 1;

            if pending.attempts >= MAX_ATTEMPTS {
                session.forget(PENDING_LOGIN);

                return Ok(Redirect::to("/login").with("status", EXPIRED));
            }

            session.put(PENDING_LOGIN, &pending);

            match answer {
                Answer::Code(_) => invalid!(code => "error.two_factor_invalid"),
                Answer::RecoveryCode(_) => invalid!(recovery_code => "error.recovery_code_invalid"),
            }
        }
    };

    rate_limit::clear(&ip_key).await?;

    session.forget(PENDING_LOGIN);

    auth.login(&user).remember(pending.remember).await?;

    session.put(CONFIRMED_AT, now_seconds());

    Ok(sessions::redirect_after_login(&user))
}

/// The pending login, unless it expired or used up its attempts, in which case it is removed.
fn live_pending_login(session: &Session) -> Option<PendingLogin> {
    let pending = session.get::<PendingLogin>(PENDING_LOGIN)?;

    if pending.expires_at <= now_seconds() || pending.attempts >= MAX_ATTEMPTS {
        session.forget(PENDING_LOGIN);

        return None;
    }

    Some(pending)
}

pub fn filled(value: &Option<String>) -> Option<&str> {
    value.as_deref().map(str::trim).filter(|value| !value.is_empty())
}

/// Accepts only a time step later than the last one used, so a code (even one still inside the
/// skew window) works once.
pub async fn accept_code(user: &mut User, code: &str) -> laravel::Result<bool> {
    let Some(secret) = user.two_factor_secret.as_deref() else {
        return Ok(false);
    };

    let Some(step) = two_factor::verify(&two_factor::totp(secret, &user.email)?, code) else {
        return Ok(false);
    };

    if user.two_factor_last_used_step.is_some_and(|last| step <= last) {
        return Ok(false);
    }

    update!(user {
        two_factor_last_used_step: step
    })
    .await?;

    Ok(true)
}

pub async fn accept_recovery_code(user: &mut User, code: &str) -> laravel::Result<bool> {
    let Some(codes) = user.two_factor_recovery_codes.as_deref() else {
        return Ok(false);
    };

    let Some(index) = two_factor::find_recovery_code(codes, code) else {
        return Ok(false);
    };

    let mut remaining = codes.clone();
    remaining.remove(index);

    update!(user {
        two_factor_recovery_codes: remaining
    })
    .await?;

    Ok(true)
}

/// The second factor that sensitive settings actions ask for on top of the confirmed password:
/// exactly one of an authenticator code or an unused recovery code.
#[laravel::input]
#[validate(authenticated)]
pub struct SecondFactor {
    #[validate(max_length(32).message("error.two_factor_invalid"))]
    pub code: Option<String>,
    #[validate(max_length(64).message("error.recovery_code_invalid"))]
    pub recovery_code: Option<String>,
}

/// Proves the second factor for a settings action, so a session that knows only the password
/// can't weaken the account. It uses the challenge's checks, so a code works once across login and
/// every action, and guesses share the challenge's per-user budget.
///
/// Returns the user as updated by the check; write to it rather than an earlier copy, which would
/// undo the used step or recovery code.
pub async fn require_second_factor(
    user_id: i64,
    code: &Option<String>,
    recovery_code: &Option<String>,
    request: &Request,
) -> laravel::Result<User> {
    let answer = match (filled(code), filled(recovery_code)) {
        (Some(code), None) => Answer::Code(code),
        (None, Some(code)) => Answer::RecoveryCode(code),
        (None, None) => invalid!(code => TWO_FACTOR_REQUIRED),
        (Some(_), Some(_)) => invalid!(code => "error.two_factor_invalid"),
    };

    let ip_key = format!("2fa-sudo:{user_id}|{}", request.ip());
    let user_key = format!("2fa-user:{user_id}");

    if rate_limit::attempt(&ip_key, Limit::per_minute(5)).await?.is_err()
        || rate_limit::attempt(&user_key, Limit::per_hour(20)).await?.is_err()
    {
        match answer {
            Answer::Code(_) => invalid!(code => "error.too_many_attempts"),
            Answer::RecoveryCode(_) => invalid!(recovery_code => "error.too_many_attempts"),
        }
    }

    let accepted = db::transaction(async |_| {
        let user = User::query()
            .filter(User::id.eq(user_id))
            .lock_for_update()
            .first()
            .await?;

        let Some(mut user) = user.filter(User::has_two_factor) else {
            return Ok(None);
        };

        let accepted = match answer {
            Answer::Code(code) => accept_code(&mut user, code).await?,
            Answer::RecoveryCode(code) => accept_recovery_code(&mut user, code).await?,
        };

        Ok(accepted.then_some(user))
    })
    .await?;

    let Some(user) = accepted else {
        record_second_factor_failure(user_id).await;

        match answer {
            Answer::Code(_) => invalid!(code => "error.two_factor_invalid"),
            Answer::RecoveryCode(_) => invalid!(recovery_code => "error.recovery_code_invalid"),
        }
    };

    rate_limit::clear(&ip_key).await?;

    Ok(user)
}

/// Five wrong codes within an hour tell the owner, at most once an hour: whoever is guessing
/// already has the password. Best effort, so a wrong code is always answered with its own error.
pub async fn record_second_factor_failure(user_id: i64) {
    if notify_second_factor_failures(user_id).await.is_err() {
        tracing::error!(
            user.id = user_id,
            event = SecurityEvent::SecondFactorFailures.kind(),
            "Security notice could not be queued"
        );
    }
}

async fn notify_second_factor_failures(user_id: i64) -> laravel::Result<()> {
    let failures = cache::increment_or_add(&format!("2fa-failures:{user_id}"), 1, 60.minutes()).await?;

    if failures < FAILURE_NOTICE_THRESHOLD
        || !cache::add(&format!("2fa-failure-notice:{user_id}"), true, 60.minutes()).await?
    {
        return Ok(());
    }

    let Some(user) = User::query().filter(User::id.eq(user_id)).first().await? else {
        return Ok(());
    };

    mail::to(&user)
        .queue(SecurityNotice::new(SecurityEvent::SecondFactorFailures, user.locale))
        .await
}
