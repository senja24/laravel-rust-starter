pub mod two_factor;

use std::collections::HashSet;

use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use serde::Serialize;

use crate::http::handlers::two_factor_challenges::{SecondFactor, TWO_FACTOR_REQUIRED, require_second_factor};
use crate::http::resources::AdminUser;
use crate::mail::{SecurityEvent, SecurityNotice, queue_notice_best_effort};
use crate::models::{Post, Role, User, UserPolicy};
use crate::support::email_restores;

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
    /// The acting admin's own second factor, needed when the change makes or unmakes an admin.
    #[fill(skip)]
    #[validate(
        max_length(32).message("validation.max_length|attribute=:attribute|max=:max"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.code",
    )]
    pub code: Option<String>,
    #[fill(skip)]
    #[validate(
        max_length(64).message("validation.max_length|attribute=:attribute|max=:max"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.recovery_code",
    )]
    pub recovery_code: Option<String>,
}

const ACTOR_NEEDS_TWO_FACTOR: &str = "error.role_change_actor_needs_two_factor";

enum RoleChange {
    Changed(Role, Box<User>),
    LastAdmin,
    FactorRequired,
    ActorNotAdmin,
}

enum Deletion {
    Deleted { was_admin: bool },
    Blocked(&'static str),
    FactorRequired,
    ActorNotAdmin,
}

pub async fn index(
    Authenticated(actor): Authenticated<User>,
    Query(filters): Query<UserFilters>,
) -> laravel::Result<Page> {
    actor.authorize(UserPolicy::view_any, ()).await?;

    let page = User::query()
        .filter(
            filters
                .search
                .as_deref()
                .map(|search| db::any([User::name.contains(search), User::email.contains(search)])),
        )
        .with_count(User::posts)
        .with_count(User::passkeys)
        .order_by(User::name)
        .order_by(User::id)
        .paginate(15)
        .await?
        .appends(&filters);

    let mut restore_pending = HashSet::new();
    for user in page.items() {
        if email_restores::has_outstanding(user.id).await? {
            restore_pending.insert(user.id);
        }
    }

    let users = page.map(|user| {
        let pending = restore_pending.contains(&user.id);
        AdminUser::from_user(user, pending)
    });

    let actor_two_factor = actor.has_two_factor();

    Ok(inertia::render(
        "Admin/Users/Index",
        props! { users, filters, actor_two_factor },
    ))
}

pub async fn edit(Authenticated(actor): Authenticated<User>, mut user: User) -> laravel::Result<Page> {
    actor.authorize(UserPolicy::update, &user).await?;

    user.load_count(User::posts).await?;
    user.load_count(User::passkeys).await?;
    let pending = email_restores::has_outstanding(user.id).await?;
    let user = AdminUser::from_user(user, pending);
    let roles = [Role::Admin, Role::Editor, Role::Writer, Role::Member];
    let actor_two_factor = actor.has_two_factor();

    Ok(inertia::render(
        "Admin/Users/Edit",
        props! { user, roles, actor_two_factor },
    ))
}

/// Any role change needs a recently confirmed password (the route's middleware). Making or
/// unmaking an admin also needs the acting admin's own authenticator code, like a two-factor reset,
/// since an admin can reach every account.
pub async fn update(
    Authenticated(actor): Authenticated<User>,
    user: User,
    form: ValidRequest<UpdateUserRole>,
) -> laravel::Result<Redirect> {
    let ip = form.request().ip().to_string();
    let input: &UpdateUserRole = &form;
    let stepped_up = user.role != input.role && (user.role == Role::Admin || input.role == Role::Admin);

    if stepped_up {
        if !actor.has_two_factor() {
            refused_role_change(&actor, &user, &ip, "acting admin has no two-factor");
            invalid!(role => ACTOR_NEEDS_TWO_FACTOR);
        }

        // Before the transaction, so a rejected code keeps its throttle count.
        if let Err(error) = require_second_factor(actor.id, &input.code, &input.recovery_code, form.request()).await {
            refused_role_change(&actor, &user, &ip, "second factor rejected");
            return Err(error);
        }
    }

    let changed = db::transaction(async |_| {
        let admins = locked_admin_ids().await?;

        // The actor may have been demoted since their request was authorized.
        if !admins.contains(&actor.id) {
            return Ok(RoleChange::ActorNotAdmin);
        }

        let last_admin = admins.len() <= 1;
        let mut user = User::query()
            .filter(User::id.eq(user.id))
            .lock_for_update()
            .first_or_fail()
            .await?;
        let previous = user.role;

        // The role may have changed since the request was checked, making this an admin change.
        if previous != input.role && (previous == Role::Admin || input.role == Role::Admin) && !stepped_up {
            return Ok(RoleChange::FactorRequired);
        }

        if user.role == Role::Admin && input.role != Role::Admin && last_admin {
            return Ok(RoleChange::LastAdmin);
        }

        update!(user { ..input }).await?;

        Ok(RoleChange::Changed(previous, Box::new(user)))
    })
    .await?;

    let (previous, user) = match changed {
        RoleChange::Changed(previous, user) => (previous, *user),
        RoleChange::LastAdmin => {
            refused_role_change(&actor, &user, &ip, "last admin");
            invalid!(role => "error.last_admin");
        }
        RoleChange::FactorRequired => {
            refused_role_change(&actor, &user, &ip, "became an admin change");
            invalid!(code => TWO_FACTOR_REQUIRED);
        }
        RoleChange::ActorNotAdmin => {
            refused_role_change(&actor, &user, &ip, "acting user is no longer an admin");
            laravel::abort!(403);
        }
    };

    if previous != user.role {
        tracing::info!(
            admin.id = actor.id,
            user.id = user.id,
            from = role_name(previous),
            to = role_name(user.role),
            ip = %ip,
            action = "role_change",
            "Administrator changed a user's role"
        );

        notify_role_change(&actor, &user, previous).await;
    }

    inertia::flash("toast", "toast.user_updated")?;

    Ok(redirect!(index))
}

/// Deleting needs a recently confirmed password (the route's middleware); deleting an admin also
/// needs the acting admin's own authenticator code, as making or unmaking one does.
pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    user: User,
    form: ValidRequest<SecondFactor>,
) -> laravel::Result<Redirect> {
    let ip = form.request().ip().to_string();

    if let Err(error) = actor.authorize(UserPolicy::delete, &user).await {
        refused_deletion(&actor, &user, &ip, "not allowed");
        return Err(error);
    }

    let stepped_up = user.role == Role::Admin;

    if stepped_up {
        if !actor.has_two_factor() {
            refused_deletion(&actor, &user, &ip, "acting admin has no two-factor");
            invalid!(two_factor => ACTOR_NEEDS_TWO_FACTOR);
        }

        // Before the transaction, so a rejected code keeps its throttle count.
        if let Err(error) = require_second_factor(actor.id, &form.code, &form.recovery_code, form.request()).await {
            refused_deletion(&actor, &user, &ip, "second factor rejected");
            return Err(error);
        }
    }

    let deletion = db::transaction(async |_| {
        let admins = locked_admin_ids().await?;

        if !admins.contains(&actor.id) {
            return Ok(Deletion::ActorNotAdmin);
        }

        let user = User::query()
            .filter(User::id.eq(user.id))
            .lock_for_update()
            .first_or_fail()
            .await?;
        let was_admin = user.role == Role::Admin;

        // Made an admin since the request was checked without a code.
        if was_admin && !stepped_up {
            return Ok(Deletion::FactorRequired);
        }

        if was_admin && admins.len() <= 1 {
            return Ok(Deletion::Blocked("toast.last_admin"));
        }

        if Post::query().filter(Post::user_id.eq(user.id)).exists().await? {
            return Ok(Deletion::Blocked("toast.user_has_posts"));
        }

        user.delete().await?;

        Ok(Deletion::Deleted { was_admin })
    })
    .await?;

    let was_admin = match deletion {
        Deletion::Deleted { was_admin } => was_admin,
        Deletion::Blocked(toast) => {
            refused_deletion(&actor, &user, &ip, toast);
            inertia::flash("toast", toast)?;

            return Ok(Redirect::back());
        }
        Deletion::FactorRequired => {
            refused_deletion(&actor, &user, &ip, "became an admin deletion");
            invalid!(code => TWO_FACTOR_REQUIRED);
        }
        Deletion::ActorNotAdmin => {
            refused_deletion(&actor, &user, &ip, "acting user is no longer an admin");
            laravel::abort!(403);
        }
    };

    tracing::info!(
        admin.id = actor.id,
        user.id = user.id,
        user.role = role_name(user.role),
        ip = %ip,
        action = "user_delete",
        "Administrator deleted a user"
    );

    if was_admin {
        let event = SecurityEvent::AdminDeletedForAdmins {
            actor: two_factor::describe(&actor),
            target: two_factor::describe(&user),
        };
        two_factor::notify_admins(event, actor.id).await;
    }

    inertia::flash("toast", "toast.user_deleted")?;

    Ok(redirect!(index))
}

fn refused_deletion(actor: &User, user: &User, ip: &str, reason: &str) {
    tracing::warn!(
        admin.id = actor.id,
        user.id = user.id,
        ip = %ip,
        reason,
        action = "user_delete",
        "User deletion refused"
    );
}

/// Locks every admin row (in id order) until the caller's transaction ends, so two requests
/// demoting or deleting admins at the same time can't both see a second admin.
pub(crate) async fn is_last_admin() -> laravel::Result<bool> {
    Ok(locked_admin_ids().await?.len() <= 1)
}

/// The ids of every admin, their rows locked (in id order) until the caller's transaction ends, so
/// a request can check under the lock that its actor is still an admin.
pub(crate) async fn locked_admin_ids() -> laravel::Result<Vec<i64>> {
    User::query()
        .filter(User::role.eq(Role::Admin))
        .order_by(User::id)
        .lock_for_update()
        .pluck(User::id)
        .await
}

fn refused_role_change(actor: &User, user: &User, ip: &str, reason: &str) {
    tracing::warn!(
        admin.id = actor.id,
        user.id = user.id,
        ip = %ip,
        reason,
        action = "role_change",
        "Role change refused"
    );
}

/// A role decides what someone can reach, so the user and every admin hear of a change. Best
/// effort, after the commit.
async fn notify_role_change(actor: &User, user: &User, previous: Role) {
    let (from, to) = (role_name(previous).to_owned(), role_name(user.role).to_owned());
    let notice = SecurityEvent::RoleChanged {
        from: from.clone(),
        to: to.clone(),
    };
    queue_notice_best_effort(user.into(), SecurityNotice::new(notice, user.locale), user.id).await;

    let event = SecurityEvent::RoleChangedForAdmins {
        actor: two_factor::describe(actor),
        target: two_factor::describe(user),
        from,
        to,
    };
    two_factor::notify_admins(event, user.id).await;
}

fn role_name(role: Role) -> &'static str {
    match role {
        Role::Admin => "admin",
        Role::Editor => "editor",
        Role::Writer => "writer",
        Role::Member => "member",
    }
}
