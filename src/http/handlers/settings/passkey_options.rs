use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::Value;
use webauthn_rs::prelude::Webauthn;

use crate::models::User;
use crate::support::passkeys;

/// Starts registering a passkey. The cap is checked first so the authenticator never stores a
/// credential the account can't keep, and existing credentials are excluded so one authenticator
/// can't register twice.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    session: Session,
    webauthn: Inject<Webauthn>,
) -> laravel::Result<Json<Value>> {
    if passkeys::count(user.id).await? >= passkeys::MAX_PER_USER {
        invalid!(passkey => passkeys::LIMIT);
    }

    let handle = passkeys::user_handle(user.id).await?;
    let exclude = passkeys::credential_ids(user.id).await?;

    let (options, state) = webauthn.start_passkey_registration(handle, &user.email, &user.name, Some(exclude))?;

    passkeys::put_state(&session, passkeys::REGISTRATION, state);

    Ok(Json(passkeys::require_resident_key(&options)?))
}
