use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::admin;
use crate::http::handlers::two_factor_challenges::{PENDING_LOGIN, PENDING_LOGIN_TTL, PendingLogin};
use crate::http::middleware::password_confirmed::CONFIRMED_AT;
use crate::models::User;
use crate::support::now_seconds;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(
        required.message("validation.required|attribute=:attribute"),
        email.message("validation.email|attribute=:attribute"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.email",
    )]
    email: String,
    #[validate(
        required.message("validation.required|attribute=attribute.password"),
        invalid = "validation.invalid|attribute=attribute.password",
    )]
    password: Password,
    #[serde(default)]
    #[validate(invalid = "validation.invalid|attribute=attribute.remember")]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("Auth/Login", props! {})
}

pub async fn store(auth: Auth<User>, session: Session, form: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);

    let key = format!("login:{}|{}", form.email.to_lowercase(), form.request().ip());

    if rate_limit::check(&key, limit).await?.is_err() {
        invalid!(email => "error.throttled");
    }

    let Some(user) = auth.validate(&form.email, &form.password).await? else {
        rate_limit::hit(&key, limit).await?;
        invalid!(email => "error.credentials");
    };

    rate_limit::clear(&key).await?;

    if user.has_two_factor() {
        session.regenerate()?;
        session.put(
            PENDING_LOGIN,
            PendingLogin {
                user_id: user.id,
                remember: form.remember,
                expires_at: now_seconds() + PENDING_LOGIN_TTL,
                attempts: 0,
            },
        );

        return Ok(Redirect::to("/two-factor-challenge"));
    }

    auth.login(&user).remember(form.remember).await?;

    session.put(CONFIRMED_AT, now_seconds());

    Ok(redirect_after_login(&user))
}

pub(crate) fn redirect_after_login(user: &User) -> Redirect {
    if user.role.can_access_admin() {
        Redirect::intended(admin::dashboard::show, ())
    } else {
        Redirect::to("/")
    }
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    inertia.clear_history();

    Ok(Redirect::to("/"))
}
