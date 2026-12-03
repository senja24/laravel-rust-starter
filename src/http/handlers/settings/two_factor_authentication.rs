use laravel::db;
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::User;
use crate::support::two_factor;

/// Starts (or restarts) a pending setup. An enabled account must be disabled first, so a
/// hijacked session can't silently swap the secret.
pub async fn store(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let user_id = user.id;

    db::transaction(async |_| {
        let user = User::query()
            .filter(User::id.eq(user_id))
            .lock_for_update()
            .first()
            .await?;

        if let Some(mut user) = user.filter(|user| !user.has_two_factor()) {
            update!(user {
                two_factor_secret: two_factor::generate_secret()
            })
            .await?;
        }

        Ok(())
    })
    .await?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    update!(user {
        two_factor_secret: None::<String>,
        two_factor_recovery_codes: None::<Vec<String>>,
        two_factor_confirmed_at: None::<Timestamp>,
        two_factor_last_used_step: None::<i64>,
    })
    .await?;

    inertia::flash("toast", "toast.two_factor_disabled")?;

    Ok(Redirect::back())
}
