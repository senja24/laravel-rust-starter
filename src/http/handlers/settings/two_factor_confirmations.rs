use laravel::auth::RememberToken;
use laravel::db;
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::str;
use laravel::validation::invalid;

use crate::models::User;
use crate::support::two_factor;

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmTwoFactor {
    #[validate(required.message("error.two_factor_invalid"), max_length(32).message("error.two_factor_invalid"))]
    code: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<ConfirmTwoFactor>,
) -> laravel::Result<Redirect> {
    let user_id = user.id;

    let confirmed = db::transaction(async |_| {
        let user = User::query()
            .filter(User::id.eq(user_id))
            .lock_for_update()
            .first()
            .await?;

        let Some(mut user) = user.filter(|user| !user.has_two_factor()) else {
            return Ok(false);
        };

        let step = match user.two_factor_secret.as_deref() {
            Some(secret) => two_factor::verify(&two_factor::totp(secret, &user.email)?, &form.code),
            None => None,
        };

        let Some(step) = step else {
            return Ok(false);
        };

        // A new remember token ends every remember cookie issued before the second factor existed.
        update!(user {
            two_factor_confirmed_at: laravel::now(),
            two_factor_last_used_step: step,
            two_factor_recovery_codes: two_factor::recovery_codes(),
            remember_token: RememberToken::from(str::random(60)),
        })
        .await?;

        Ok(true)
    })
    .await?;

    if !confirmed {
        invalid!(code => "error.two_factor_invalid");
    }

    inertia::flash("toast", "toast.two_factor_enabled")?;

    Ok(Redirect::back())
}
