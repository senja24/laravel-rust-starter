use laravel::auth::Passwords;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    token: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

#[laravel::auth::page(reset_password)]
pub async fn create(
    passwords: Passwords<User>,
    Params(token): Params<String>,
    Query(ResetLink { email }): Query<ResetLink>,
) -> laravel::Result<Page> {
    let expired = passwords.validate(&email, &token).await?.is_none();

    Ok(inertia::render(
        "Auth/ResetPassword",
        props! { "token" => token, "email" => email, "expired" => expired },
    ))
}

pub async fn store(passwords: Passwords<User>, Valid(form): Valid<ResetPassword>) -> laravel::Result<Redirect> {
    if passwords.validate(&form.email, &form.token).await?.is_none() {
        invalid!(email => "error.reset_token_invalid");
    }

    passwords.reset(&form.email, &form.token, &form.password).await?;

    Ok(Redirect::to("/login").with("status", "status.password_reset"))
}
