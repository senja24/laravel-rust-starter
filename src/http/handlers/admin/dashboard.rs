use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::admin::posts::abilities_for;
use crate::http::resources::{AdminPost, DashboardStats};
use crate::models::{Post, PostPolicy, User};

#[derive(db::FromRow)]
struct Counts {
    posts: i64,
    published: i64,
    drafts: i64,
    categories: Option<i64>,
    tags: Option<i64>,
    users: Option<i64>,
}

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(PostPolicy::view_any, ()).await?;

    let own_only = user.role.sees_only_own_posts();
    let scoped = || Post::query().filter(own_only.then(|| Post::user_id.eq(user.id)));
    let manages_taxonomy = user.role.can_manage_taxonomy();

    // One round trip: the post counts are conditional aggregates, and the taxonomy and user
    // counts are scalar subqueries that only run for roles allowed to see them.
    let categories = match manages_taxonomy {
        true => db::raw!("(select count(*) from categories)"),
        false => db::raw!("null::bigint"),
    };
    let tags = match manages_taxonomy {
        true => db::raw!("(select count(*) from tags)"),
        false => db::raw!("null::bigint"),
    };
    let users = match user.role.can_manage_users() {
        true => db::raw!("(select count(*) from users)"),
        false => db::raw!("null::bigint"),
    };

    let counts: Counts = db::table("posts")
        .select([
            db::raw!("count(*)").alias("posts"),
            db::raw!("count(*) filter (where status = 'published')").alias("published"),
            db::raw!("count(*) filter (where status = 'draft')").alias("drafts"),
            categories.alias("categories"),
            tags.alias("tags"),
            users.alias("users"),
        ])
        .filter(own_only.then(|| col("user_id").eq(user.id)))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("the dashboard counts returned no row"))?;

    let stats = DashboardStats {
        posts: counts.posts.unsigned_abs(),
        published: counts.published.unsigned_abs(),
        drafts: counts.drafts.unsigned_abs(),
        categories: counts.categories.map(i64::unsigned_abs),
        tags: counts.tags.map(i64::unsigned_abs),
        users: counts.users.map(i64::unsigned_abs),
    };

    let recent = scoped()
        .with((Post::user, Post::category))
        .order_by(Post::updated_at.desc())
        .order_by(Post::id.desc())
        .limit(5)
        .get()
        .await?;

    let mut recent_posts = Vec::with_capacity(recent.len());
    for post in recent {
        let can = abilities_for(&user, &post).await?;
        recent_posts.push(AdminPost {
            body_html: None,
            ..AdminPost::from_post(post, can)
        });
    }

    Ok(inertia::render("Admin/Dashboard", props! { stats, recent_posts }))
}
