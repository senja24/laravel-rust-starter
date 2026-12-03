use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;
use crate::support::passkeys;

pub async fn edit(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let enabled = user.has_two_factor();
    let recovery_codes_remaining = match &user.two_factor_recovery_codes {
        Some(codes) if enabled => codes.len(),
        _ => 0,
    };

    let two_factor = json!({
        "enabled": enabled,
        "setup_pending": user.two_factor_secret.is_some() && !enabled,
        "recovery_codes_remaining": recovery_codes_remaining,
    });

    let passkeys = passkeys::list(user.id).await?;

    Ok(inertia::render("Settings/Security", props! { two_factor, passkeys }))
}
