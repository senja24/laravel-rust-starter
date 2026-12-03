use laravel::auth::Auth;
use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};
use webauthn_rs::prelude::{
    DiscoverableAuthentication, Passkey as Credential, PublicKeyCredential, Webauthn, WebauthnError,
};

use crate::http::handlers::admin;
use crate::http::middleware::password_confirmed::CONFIRMED_AT;
use crate::models::{Passkey, User};
use crate::support::passkeys;

/// Signs in with a discoverable passkey. User verification is required, so the passkey is
/// already two factors and the TOTP challenge is skipped. It never counts as a password
/// confirmation.
pub async fn store(
    auth: Auth<User>,
    session: Session,
    webauthn: Inject<Webauthn>,
    request: Request,
) -> laravel::Result<Json<Value>> {
    let state = passkeys::pull_state::<DiscoverableAuthentication>(&session, passkeys::LOGIN);

    let Some(user) = verify(&webauthn, state, &request).await? else {
        invalid!(passkey => passkeys::FAILED);
    };

    session.forget(CONFIRMED_AT);

    auth.login(&user).await?;

    let redirect = if user.role.can_access_admin() {
        let intended = Redirect::intended(admin::dashboard::show, ()).into_response();
        intended
            .headers()
            .get("location")
            .and_then(|location| location.to_str().ok())
            .and_then(|location| passkeys::intended_path(location, &request.origin()))
            .unwrap_or_else(|| "/admin".to_owned())
    } else {
        "/".to_owned()
    };

    Ok(Json(json!({ "redirect": redirect })))
}

/// The signed-in user, or `None` once the refusal is logged. Infrastructure errors still fail the
/// request as errors.
async fn verify(
    webauthn: &Webauthn,
    state: Option<DiscoverableAuthentication>,
    request: &Request,
) -> laravel::Result<Option<User>> {
    let Some(state) = state else {
        tracing::warn!("Passkey login without a pending challenge");
        return Ok(None);
    };

    let credential = match request
        .json::<Value>()
        .map_err(|_| "body is not JSON")
        .and_then(|body| serde_json::from_value::<PublicKeyCredential>(body).map_err(|_| "body is not an assertion"))
    {
        Ok(credential) => credential,
        Err(reason) => {
            tracing::warn!(reason = ?reason, "Passkey login assertion unreadable");
            return Ok(None);
        }
    };

    let (handle, raw_id) = match webauthn.identify_discoverable_authentication(&credential) {
        Ok(identified) => identified,
        Err(error) => {
            tracing::warn!(error = ?error, "Passkey login assertion unidentified");
            return Ok(None);
        }
    };

    let credential_id = passkeys::encode_id(raw_id);
    let owner = passkeys::owner_of_handle(handle).await?;

    db::transaction(async |_| {
        let passkey = Passkey::query()
            .filter(Passkey::credential_id.eq(&credential_id))
            .lock_for_update()
            .first()
            .await?;

        let Some(mut passkey) = passkey else {
            tracing::warn!("Passkey login with an unknown credential");
            return Ok(None);
        };

        if owner != Some(passkey.user_id) {
            tracing::warn!(
                passkey.id = passkey.id,
                user.id = passkey.user_id,
                handle_owner.id = owner,
                "Passkey login user handle does not belong to the credential's owner"
            );
            return Ok(None);
        }

        let mut stored = match serde_json::from_value::<Credential>(passkey.credential.clone()) {
            Ok(stored) => stored,
            Err(error) => {
                tracing::warn!(passkey.id = passkey.id, user.id = passkey.user_id, error = ?error, "Passkey login stored credential unreadable");
                return Ok(None);
            }
        };

        let result = match webauthn.finish_discoverable_authentication_v2(&credential, state, &stored) {
            Ok(result) => result,
            Err(WebauthnError::CredentialPossibleCompromise) => {
                tracing::error!(
                    passkey.id = passkey.id,
                    user.id = passkey.user_id,
                    "Passkey login counter regressed; the authenticator may be cloned"
                );
                return Ok(None);
            }
            Err(error) => {
                tracing::warn!(passkey.id = passkey.id, user.id = passkey.user_id, error = ?error, "Passkey login assertion rejected");
                return Ok(None);
            }
        };

        stored.update_credential(&result);

        update!(passkey {
            credential: serde_json::to_value(&stored)?,
            sign_count: i64::from(result.counter()),
            last_used_at: laravel::now(),
        })
        .await?;

        let Some(user) = User::find(passkey.user_id).await? else {
            tracing::warn!(passkey.id = passkey.id, user.id = passkey.user_id, "Passkey login for a missing user");
            return Ok(None);
        };

        tracing::info!(passkey.id = passkey.id, user.id = user.id, "Passkey login verified");

        Ok(Some(user))
    })
    .await
}
