use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::User;
use crate::support::two_factor;

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    let codes = user
        .two_factor_recovery_codes
        .as_deref()
        .filter(|_| user.has_two_factor())
        .or_abort(404)?;

    Ok(Json(codes.clone()).with_header("cache-control", "no-store"))
}

pub async fn store(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    if !user.has_two_factor() {
        laravel::abort!(404);
    }

    update!(user {
        two_factor_recovery_codes: two_factor::recovery_codes()
    })
    .await?;

    inertia::flash("toast", "toast.recovery_codes_regenerated")?;

    Ok(Redirect::back())
}
