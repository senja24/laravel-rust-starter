use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};

use crate::mail::language_of;
use crate::models::User;
use crate::support::{clean_person_name, email_restores};

/// Also the error when a name is only hidden or separator characters, which aren't kept.
pub const NAME_REQUIRED: &str = "validation.required|attribute=attribute.name";

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(
        required.message("validation.required|attribute=:attribute"),
        max_length(255).message("validation.max_length|attribute=:attribute|max=:max"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.name",
    )]
    name: String,
    #[transform(lowercase)]
    #[validate(
        required.message("validation.required|attribute=:attribute"),
        email.message("validation.email|attribute=:attribute"),
        max_length(255).message("validation.max_length|attribute=:attribute|max=:max"),
        unique(User::email).message("validation.unique|attribute=:attribute"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.email",
    )]
    email: String,
    #[validate(
        required.message("validation.required|attribute=attribute.password"),
        password(min = 8).message("validation.password|attribute=attribute.password|min=:min"),
        confirmed.message("validation.confirmed|attribute=attribute.password"),
        invalid = "validation.invalid|attribute=attribute.password",
    )]
    password: Password,
}

pub async fn create() -> Page {
    inertia::render("Auth/Register", props! {})
}

pub async fn store(auth: Auth<User>, form: ValidRequest<Register>) -> laravel::Result<Redirect> {
    let Some(name) = clean_person_name(&form.name) else {
        invalid!(name => NAME_REQUIRED);
    };

    // An address whose owner can still undo an email change stays theirs until the link expires.
    if email_restores::is_held(&form.email, None).await? {
        invalid!(email => "validation.unique|attribute=attribute.email");
    }

    let user = create!(User {
        name: &name,
        email: &form.email,
        password: &form.password,
        locale: language_of(form.request()),
    })
    .await?;

    auth.login(&user).await?;

    inertia::flash("toast", "toast.registered")?;

    Ok(Redirect::to("/"))
}
