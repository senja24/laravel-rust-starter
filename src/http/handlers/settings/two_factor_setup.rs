use laravel::prelude::*;
use serde_json::json;

use crate::models::User;
use crate::support::two_factor;

/// Served only while the setup is pending, so the secret is never shown again once confirmed.
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    let secret = user
        .two_factor_secret
        .as_deref()
        .filter(|_| !user.has_two_factor())
        .or_abort(404)?;

    let svg = two_factor::qr_svg(&two_factor::totp(secret, &user.email)?)?;

    Ok(Json(json!({ "svg": svg, "secret_key": secret })).with_header("cache-control", "no-store"))
}
