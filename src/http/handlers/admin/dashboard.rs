use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::admin::posts::abilities_for;
use crate::http::resources::{AdminPost, DashboardStats};
use crate::models::{Category, Post, PostPolicy, PostStatus, Tag, User};

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(PostPolicy::view_any, ()).await?;

    let own_only = user.role.sees_only_own_posts();
    let scoped = || Post::query().filter(own_only.then(|| Post::user_id.eq(user.id)));
    let manages_taxonomy = user.role.can_manage_taxonomy();

    let stats = DashboardStats {
        posts: scoped().count().await?,
        published: scoped().filter(Post::is_published()).count().await?,
        drafts: scoped().filter(Post::status.eq(PostStatus::Draft)).count().await?,
        categories: match manages_taxonomy {
            true => Some(Category::query().count().await?),
            false => None,
        },
        tags: match manages_taxonomy {
            true => Some(Tag::query().count().await?),
            false => None,
        },
        users: match user.role.can_manage_users() {
            true => Some(User::query().count().await?),
            false => None,
        },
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
