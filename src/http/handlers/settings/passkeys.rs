use laravel::db;
use laravel::inertia;
use laravel::mail;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Deserialize;
use serde_json::{Value, json};
use webauthn_rs::prelude::{RegisterPublicKeyCredential, Webauthn};

use crate::mail::{SecurityEvent, SecurityNotice, tolerate_unsent_notice};
use crate::models::{Passkey, User};
use crate::support::email_restores;
use crate::support::passkeys::{self, NAME_INVALID, PendingRegistration};

enum Stored {
    Created(i64),
    Exists,
    Limit,
    /// The password changed or two-factor was enabled while the ceremony ran.
    Stale,
    RestorePending,
}

// Not `Valid<T>`: the challenge must be pulled from the session before the body is parsed.
#[derive(Deserialize)]
struct Registration {
    name: Option<String>,
    credential: RegisterPublicKeyCredential,
}

/// Finishes a registration started by `passkey_options::store`. The state is taken out of the
/// session before anything else, so every outcome, including garbage, uses up the challenge.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    session: Session,
    webauthn: Inject<Webauthn>,
    request: Request,
) -> laravel::Result<(StatusCode, Json<Value>)> {
    let pending = passkeys::pull_state::<PendingRegistration>(&session, passkeys::REGISTRATION);
    let body = request
        .json::<Value>()
        .map_err(|_| "body is not JSON")
        .and_then(|body| serde_json::from_value::<Registration>(body).map_err(|_| "body is not a registration"));

    let Some(pending) = pending else {
        tracing::warn!(user.id = user.id, "Passkey registration without a pending challenge");
        invalid!(passkey => passkeys::FAILED);
    };

    if !pending.consume_nonce().await? {
        tracing::warn!(user.id = user.id, "Passkey registration challenge already used");
        invalid!(passkey => passkeys::FAILED);
    }

    if !pending.password_unchanged(user.password.as_str()) {
        tracing::warn!(user.id = user.id, "Passkey registration after a password change");
        invalid!(passkey => passkeys::FAILED);
    }

    // Also refuses a challenge issued before two-factor was enabled.
    if user.has_two_factor() && !pending.two_factor_verified {
        tracing::warn!(
            user.id = user.id,
            "Passkey registration without a verified second factor"
        );
        invalid!(passkey => passkeys::TWO_FACTOR_REQUIRED);
    }

    let body = match body {
        Ok(body) => body,
        Err(reason) => {
            tracing::warn!(user.id = user.id, reason = ?reason, "Passkey registration body unreadable");
            invalid!(passkey => passkeys::FAILED);
        }
    };

    let name = match passkeys::clean_name(body.name.as_deref().unwrap_or_default()) {
        Ok(name) => name,
        Err(NAME_INVALID) => invalid!(name => passkeys::NAME_INVALID),
        Err(_) => invalid!(name => passkeys::NAME_CHARACTERS),
    };

    if passkeys::count(user.id).await? >= passkeys::MAX_PER_USER {
        invalid!(passkey => passkeys::LIMIT);
    }

    let passkey = match webauthn.finish_passkey_registration(&body.credential, &pending.state) {
        Ok(passkey) => passkey,
        Err(error) => {
            tracing::warn!(user.id = user.id, error = ?error, "Passkey registration failed");
            invalid!(passkey => passkeys::FAILED);
        }
    };

    let credential_id = passkeys::encode_id(passkey.cred_id());
    let credential = serde_json::to_value(&passkey)?;
    let language = user.locale;

    let stored = db::transaction(async |_| {
        // Serializes registrations per user so the cap holds under concurrent requests...
        let locked = User::query()
            .filter(User::id.eq(user.id))
            .lock_for_update()
            .first_or_fail()
            .await?;

        // Checked again under the lock, so a reset or a two-factor confirmation that lands while
        // the authenticator was busy still ends this ceremony.
        if !pending.password_unchanged(locked.password.as_str())
            || (locked.has_two_factor() && !pending.two_factor_verified)
        {
            return Ok(Stored::Stale);
        }

        if email_restores::has_outstanding(user.id).await? {
            return Ok(Stored::RestorePending);
        }

        if Passkey::query()
            .filter(Passkey::credential_id.eq(&credential_id))
            .exists()
            .await?
        {
            return Ok(Stored::Exists);
        }

        if passkeys::count(user.id).await? >= passkeys::MAX_PER_USER {
            return Ok(Stored::Limit);
        }

        let passkey = create!(Passkey {
            user_id: user.id,
            name: name.as_str(),
            credential_id: credential_id.clone(),
            credential,
        })
        .await?;

        // Rendered here, so a notice that can't be built rolls the passkey back. The queue push
        // happens after the commit; if that fails, the passkey stays and the failure is logged.
        mail::to(&user)
            .queue(SecurityNotice::new(SecurityEvent::PasskeyAdded(name.clone()), language))
            .await?;

        Ok(Stored::Created(passkey.id))
    })
    .await;

    // Only a created passkey queues mail, so a committed transaction whose notice failed made one.
    match tolerate_unsent_notice(stored, "passkey_added", user.id) {
        Ok(Some(Stored::Created(passkey_id))) => {
            tracing::info!(passkey.id = passkey_id, user.id = user.id, "Passkey added");
            Ok((StatusCode::CREATED, Json(json!({ "toast": "toast.passkey_added" }))))
        }
        Ok(None) => Ok((StatusCode::CREATED, Json(json!({ "toast": "toast.passkey_added" })))),
        Ok(Some(Stored::Exists)) => invalid!(passkey => passkeys::EXISTS),
        Err(error) if db::is_unique_violation(&error) => invalid!(passkey => passkeys::EXISTS),
        Ok(Some(Stored::Limit)) => invalid!(passkey => passkeys::LIMIT),
        Ok(Some(Stored::RestorePending)) => invalid!(passkey => passkeys::RESTORE_PENDING),
        Ok(Some(Stored::Stale)) => {
            tracing::warn!(
                user.id = user.id,
                "Passkey registration outlived a password or two-factor change"
            );
            invalid!(passkey => passkeys::FAILED)
        }
        Err(error) => Err(error),
    }
}

/// Owner only; another user's passkey answers 404 so its existence isn't revealed.
pub async fn destroy(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let passkey = Passkey::query()
        .filter(Passkey::id.eq(id))
        .filter(Passkey::user_id.eq(user.id))
        .first_or_fail()
        .await?;
    let passkey_id = passkey.id;
    let name = passkey.name.clone();

    let language = user.locale;

    let removed = db::transaction(async |_| {
        passkey.delete().await?;

        mail::to(&user)
            .queue(SecurityNotice::new(SecurityEvent::PasskeyRemoved(name), language))
            .await
    })
    .await;
    tolerate_unsent_notice(removed, "passkey_removed", user.id)?;

    tracing::info!(passkey.id = passkey_id, user.id = user.id, "Passkey removed");

    inertia::flash("toast", "toast.passkey_removed")?;

    Ok(Redirect::back())
}
