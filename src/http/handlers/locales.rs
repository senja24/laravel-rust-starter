use laravel::cookie::Cookie;
use laravel::prelude::*;

use crate::models::Language;

#[laravel::input]
#[validate(anyone)]
pub struct SetLocale {
    locale: Language,
}

pub async fn store(Valid(form): Valid<SetLocale>) -> Redirect {
    let locale = match form.locale {
        Language::Id => "id",
        Language::En => "en",
    };

    Redirect::back().with_cookie(Cookie::new("locale", locale).forever())
}
