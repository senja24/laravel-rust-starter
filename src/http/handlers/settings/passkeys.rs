use laravel::db::{self, col};
use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Deserialize;
use serde_json::{Value, json};
use webauthn_rs::prelude::{PasskeyRegistration, RegisterPublicKeyCredential, Webauthn};

use crate::models::{Passkey, User};
use crate::support::passkeys;

enum Stored {
    Created(i64),
    Exists,
    Limit,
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
    let state = passkeys::pull_state::<PasskeyRegistration>(&session, passkeys::REGISTRATION);
    let body = request
        .json::<Value>()
        .map_err(|_| "body is not JSON")
        .and_then(|body| serde_json::from_value::<Registration>(body).map_err(|_| "body is not a registration"));

    let Some(state) = state else {
        tracing::warn!(user.id = user.id, "Passkey registration without a pending challenge");
        invalid!(passkey => passkeys::FAILED);
    };

    let body = match body {
        Ok(body) => body,
        Err(reason) => {
            tracing::warn!(user.id = user.id, reason = ?reason, "Passkey registration body unreadable");
            invalid!(passkey => passkeys::FAILED);
        }
    };

    let name = body.name.as_deref().map(str::trim).unwrap_or_default();

    if name.is_empty() || name.chars().count() > passkeys::NAME_MAX {
        invalid!(name => passkeys::NAME_INVALID);
    }

    if passkeys::count(user.id).await? >= passkeys::MAX_PER_USER {
        invalid!(passkey => passkeys::LIMIT);
    }

    let passkey = match webauthn.finish_passkey_registration(&body.credential, &state) {
        Ok(passkey) => passkey,
        Err(error) => {
            tracing::warn!(user.id = user.id, error = ?error, "Passkey registration failed");
            invalid!(passkey => passkeys::FAILED);
        }
    };

    let credential_id = passkeys::encode_id(passkey.cred_id());
    let credential = serde_json::to_value(&passkey)?;

    let stored = db::transaction(async |_| {
        // Serializes registrations per user so the cap holds under concurrent requests...
        db::table("users")
            .filter(col("id").eq(user.id))
            .lock_for_update()
            .value::<i64>("id")
            .await?;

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
            name: name,
            credential_id: credential_id.clone(),
            credential,
        })
        .await?;

        Ok(Stored::Created(passkey.id))
    })
    .await;

    match stored {
        Ok(Stored::Created(passkey_id)) => {
            tracing::info!(passkey.id = passkey_id, user.id = user.id, "Passkey added");
            Ok((StatusCode::CREATED, Json(json!({ "toast": "toast.passkey_added" }))))
        }
        Ok(Stored::Exists) => invalid!(passkey => passkeys::EXISTS),
        Err(error) if db::is_unique_violation(&error) => invalid!(passkey => passkeys::EXISTS),
        Ok(Stored::Limit) => invalid!(passkey => passkeys::LIMIT),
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

    passkey.delete().await?;

    tracing::info!(passkey.id = passkey_id, user.id = user.id, "Passkey removed");

    inertia::flash("toast", "toast.passkey_removed")?;

    Ok(Redirect::back())
}
