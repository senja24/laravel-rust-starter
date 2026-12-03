use laravel::auth::{Auth, Authenticated};
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::Timestamp;
use laravel::validation::invalid;

use crate::http::handlers::admin::users::is_last_admin;
use crate::models::{Post, Role, User};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    email: String,
    current_password: Option<Password>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteAccount {
    #[validate(required, current_password.message("error.password_incorrect"))]
    password: Password,
}

pub async fn edit() -> Page {
    inertia::render("Settings/Profile", props! {})
}

pub async fn update(
    auth: Auth<User>,
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    let email_changed = form.email != user.email;

    if email_changed {
        confirm_email_change(&auth, &user, form.current_password.as_ref()).await?;
    }

    let mut update = user.update().name(form.name.as_str()).email(form.email.as_str());

    if email_changed {
        update = update.email_verified_at(None::<Timestamp>);
    }

    update.await?;

    inertia::flash("toast", "toast.profile_updated")?;

    Ok(Redirect::back())
}

pub async fn destroy(
    auth: Auth<User>,
    inertia: Inertia,
    Authenticated(user): Authenticated<User>,
    Valid(_form): Valid<DeleteAccount>,
) -> laravel::Result<Redirect> {
    let blocked = db::transaction(async |_| {
        let last_admin = is_last_admin().await?;
        let user = User::find_or_fail(user.id).await?;

        if user.role == Role::Admin && last_admin {
            return Ok(Some("toast.last_admin"));
        }

        if Post::query().filter(Post::user_id.eq(user.id)).exists().await? {
            return Ok(Some("toast.user_has_posts"));
        }

        user.delete().await?;

        Ok(None)
    })
    .await?;

    if let Some(toast) = blocked {
        inertia::flash("toast", toast)?;

        return Ok(Redirect::back());
    }

    auth.logout().await?;

    inertia.clear_history();

    inertia::flash("toast", "toast.account_deleted")?;

    Ok(Redirect::to("/"))
}

async fn confirm_email_change(auth: &Auth<User>, user: &User, password: Option<&Password>) -> laravel::Result<()> {
    let limit = Limit::per_minute(5);
    let key = format!("profile-email:{}", user.id);

    if rate_limit::check(&key, limit).await?.is_err() {
        invalid!(current_password => "error.too_many_attempts");
    }

    let confirmed = match password {
        Some(password) => auth.validate(&user.email, password).await?.is_some(),
        None => false,
    };

    if !confirmed {
        rate_limit::hit(&key, limit).await?;
        invalid!(current_password => "error.password_incorrect");
    }

    rate_limit::clear(&key).await?;

    Ok(())
}
