use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::http::resources::AdminUser;
use crate::models::{Post, Role, User, UserPolicy};

#[laravel::query]
#[derive(Serialize)]
pub struct UserFilters {
    #[validate(max_length(100))]
    pub search: Option<String>,
}

#[laravel::input(fills = User)]
#[validate(authorize(UserPolicy::update, route("user")))]
pub struct UpdateUserRole {
    #[validate(
        required.message("validation.required|attribute=:attribute"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.role",
    )]
    pub role: Role,
}

pub async fn index(
    Authenticated(actor): Authenticated<User>,
    Query(filters): Query<UserFilters>,
) -> laravel::Result<Page> {
    actor.authorize(UserPolicy::view_any, ()).await?;

    let users = User::query()
        .filter(
            filters
                .search
                .as_deref()
                .map(|search| db::any([User::name.contains(search), User::email.contains(search)])),
        )
        .with_count(User::posts)
        .order_by(User::name)
        .order_by(User::id)
        .paginate(15)
        .await?
        .appends(&filters)
        .map(AdminUser::from_user);

    Ok(inertia::render("Admin/Users/Index", props! { users, filters }))
}

pub async fn edit(Authenticated(actor): Authenticated<User>, mut user: User) -> laravel::Result<Page> {
    actor.authorize(UserPolicy::update, &user).await?;

    user.load_count(User::posts).await?;
    let user = AdminUser::from_user(user);
    let roles = [Role::Admin, Role::Editor, Role::Writer, Role::Member];

    Ok(inertia::render("Admin/Users/Edit", props! { user, roles }))
}

pub async fn update(user: User, Valid(input): Valid<UpdateUserRole>) -> laravel::Result<Redirect> {
    let demotes_last_admin = db::transaction(async |_| {
        let last_admin = is_last_admin().await?;
        let mut user = User::find_or_fail(user.id).await?;

        if user.role == Role::Admin && input.role != Role::Admin && last_admin {
            return Ok(true);
        }

        update!(user { ..&input }).await?;

        Ok(false)
    })
    .await?;

    if demotes_last_admin {
        invalid!(role => "error.last_admin");
    }

    inertia::flash("toast", "toast.user_updated")?;

    Ok(redirect!(index))
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, user: User) -> laravel::Result<Redirect> {
    actor.authorize(UserPolicy::delete, &user).await?;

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

    inertia::flash("toast", "toast.user_deleted")?;

    Ok(redirect!(index))
}

/// Locks every admin row (in id order) until the caller's transaction ends, so two requests
/// demoting or deleting admins at the same time can't both see a second admin.
pub(crate) async fn is_last_admin() -> laravel::Result<bool> {
    let admins = User::query()
        .filter(User::role.eq(Role::Admin))
        .order_by(User::id)
        .lock_for_update()
        .get()
        .await?;

    Ok(admins.len() <= 1)
}
