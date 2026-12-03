use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use serde_json::Value;
use webauthn_rs::prelude::Webauthn;

use crate::http::handlers::two_factor_challenges::{SecondFactor, require_second_factor};
use crate::models::User;
use crate::support::email_restores;
use crate::support::passkeys::{self, PendingRegistration};

/// Starts registering a passkey. The cap is checked first so the authenticator never stores a
/// credential the account can't keep, and existing credentials are excluded so one authenticator
/// can't register twice.
///
/// A passkey signs in without the second factor, so with two-factor enabled the challenge is only
/// issued once that factor is proven, and the proof is stored with the challenge.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    session: Session,
    webauthn: Inject<Webauthn>,
    form: ValidRequest<SecondFactor>,
) -> laravel::Result<Json<Value>> {
    if passkeys::count(user.id).await? >= passkeys::MAX_PER_USER {
        invalid!(passkey => passkeys::LIMIT);
    }

    if email_restores::has_outstanding(user.id).await? {
        invalid!(passkey => passkeys::RESTORE_PENDING);
    }

    let two_factor_verified = user.has_two_factor();

    if two_factor_verified {
        require_second_factor(user.id, &form.code, &form.recovery_code, form.request()).await?;
    }

    let handle = passkeys::user_handle(user.id).await?;
    let exclude = passkeys::credential_ids(user.id).await?;

    let (options, state) = webauthn.start_passkey_registration(handle, &user.email, &user.name, Some(exclude))?;

    let pending = PendingRegistration::start(state, two_factor_verified, user.id, user.password.as_str()).await?;

    passkeys::put_state(&session, passkeys::REGISTRATION, pending);

    Ok(Json(passkeys::require_resident_key(&options)?))
}
