use laravel::inertia::{self, Page, props};

use crate::http::resources::PostSummary;
use crate::models::Post;

#[laravel::auth::page(home)]
pub async fn show() -> laravel::Result<Page> {
    let latest_posts: Vec<PostSummary> = Post::query()
        .filter(Post::is_published())
        .filter(Post::published_at.is_not_null())
        .with((Post::user, Post::category, Post::tags))
        .order_by(Post::published_at.desc())
        .order_by(Post::id.desc())
        .limit(3)
        .get()
        .await?
        .iter()
        .map(PostSummary::from_post)
        .collect();

    Ok(inertia::render("Welcome", props! { latest_posts }))
}
