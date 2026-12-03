use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::http::resources::AuthUser;
use crate::models::{Language, User};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let locale = match request.cookie("locale").as_deref() {
            Some("en") => Language::En,
            _ => Language::Id,
        };

        // Untrusted, client-writable cookie: only these three values are ever shared.
        let appearance = match request.cookie("appearance").as_deref() {
            Some("light") => "light",
            Some("dark") => "dark",
            _ => "system",
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            locale => locale,
            appearance => appearance,
            auth => json!({ "user": user.map(AuthUser::from) }),
        })
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
