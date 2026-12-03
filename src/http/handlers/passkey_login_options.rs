use laravel::prelude::*;
use webauthn_rs::prelude::{RequestChallengeResponse, Webauthn};

use crate::support::passkeys;

/// Starts a usernameless sign-in. The crate asks for conditional mediation (autofill), which a
/// button-triggered prompt can't use, so it is cleared.
pub async fn store(session: Session, webauthn: Inject<Webauthn>) -> laravel::Result<Json<RequestChallengeResponse>> {
    let (mut options, state) = webauthn.start_discoverable_authentication()?;
    options.mediation = None;

    passkeys::put_state(&session, passkeys::LOGIN, state);

    Ok(Json(options))
}
