use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::middleware::password_confirmed::{CONFIRMED_AT, INTENDED};
use crate::support::{now_seconds, safe_path};

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmPassword {
    #[validate(
        required.message("validation.required|attribute=attribute.password"),
        current_password.message("error.password_incorrect"),
        invalid = "validation.invalid|attribute=attribute.password",
    )]
    password: Password,
}

pub async fn create() -> Page {
    inertia::render("Auth/ConfirmPassword", props! {})
}

pub async fn store(session: Session, Valid(_form): Valid<ConfirmPassword>) -> Redirect {
    session.put(CONFIRMED_AT, now_seconds());

    let intended = session.pull::<String>(INTENDED);

    match intended.as_deref().and_then(safe_path) {
        Some(path) => Redirect::to(path),
        None => Redirect::to("/settings/security"),
    }
}
