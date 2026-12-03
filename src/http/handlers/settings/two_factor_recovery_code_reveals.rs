use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::http::handlers::two_factor_challenges::{SecondFactor, require_second_factor};
use crate::models::User;

/// Shows the recovery codes once the second factor is proven. A POST, so the code that unlocks
/// them travels in the body and never in a URL.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    form: ValidRequest<SecondFactor>,
) -> laravel::Result<Response> {
    if !user.has_two_factor() {
        laravel::abort!(404);
    }

    // The user as the check left it, so a recovery code used to get here isn't listed.
    let user = require_second_factor(user.id, &form.code, &form.recovery_code, form.request()).await?;
    let codes = user.two_factor_recovery_codes.as_deref().or_abort(404)?;

    Ok(Json(codes.clone()).with_header("cache-control", "no-store"))
}
