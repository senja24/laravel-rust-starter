use laravel::auth::Passwords;
use laravel::inertia::{self, Page, props};
use laravel::mail;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::http::handlers::password_resets;
use crate::mail::ResetPasswordLink;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(
        required.message("validation.required|attribute=:attribute"),
        email.message("validation.email|attribute=:attribute"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.email",
    )]
    email: String,
}

pub async fn create() -> Page {
    inertia::render("Auth/ForgotPassword", props! {})
}

pub async fn store(passwords: Passwords<User>, form: ValidRequest<ForgotPassword>) -> laravel::Result<Redirect> {
    let email = form.email.as_str();

    passwords
        .send_reset_link_with(email, async |user, token| {
            // `route!` takes its host from the request's Host header, which the client controls,
            // so only the path is kept. The framework rejects a host containing '/'.
            let route = route!(password_resets::create, token = &token, email = email)?;
            let url = reset_url(&laravel::config().app.url, &route)
                .ok_or_else(|| laravel::Error::msg("the reset route has no path"))?;

            // The account's language, not the requester's: anyone can ask for a reset of any
            // address, and the email goes to the owner.
            let language = user.locale;

            mail::to(&user).queue(ResetPasswordLink { url, language }).await
        })
        .await?;

    Ok(Redirect::back().with("status", "status.reset_link_sent"))
}

/// `app_url` followed by the path and query of the absolute URL `route`, or `None` when `route`
/// has no path.
pub fn reset_url(app_url: &str, route: &str) -> Option<String> {
    let (_, rest) = route.split_once("://")?;
    let path = &rest[rest.find('/')?..];

    Some(format!("{}{path}", app_url.trim_end_matches('/')))
}
