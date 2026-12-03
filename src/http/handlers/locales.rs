use laravel::auth::Auth;
use laravel::cookie::Cookie;
use laravel::prelude::*;

use crate::models::{Language, User};

#[laravel::input]
#[validate(anyone)]
pub struct SetLocale {
    #[validate(
        required.message("validation.required|attribute=:attribute"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.language",
    )]
    locale: Language,
}

/// The cookie drives the interface; a signed-in user's choice is also stored, so mail about their
/// account uses it whoever triggers the mail.
pub async fn store(auth: Auth<User>, Valid(form): Valid<SetLocale>) -> laravel::Result<Redirect> {
    if let Some(mut user) = auth.user().await? {
        user.update().locale(form.locale).await?;
    }

    let locale = match form.locale {
        Language::Id => "id",
        Language::En => "en",
    };

    Ok(Redirect::back().with_cookie(Cookie::new("locale", locale).forever()))
}
