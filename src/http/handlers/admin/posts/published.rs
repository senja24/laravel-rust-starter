use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::{Post, PostPolicy, PostStatus, User};

pub async fn store(Authenticated(user): Authenticated<User>, mut post: Post) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::publish, &post).await?;

    if post.status == PostStatus::Published {
        return Ok(Redirect::back());
    }

    update!(post {
        status: PostStatus::Published,
        published_at: laravel::now(),
    })
    .await?;

    inertia::flash("toast", "toast.post_published")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, mut post: Post) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::publish, &post).await?;

    update!(post {
        status: PostStatus::Draft,
        published_at: None::<Timestamp>,
    })
    .await?;

    inertia::flash("toast", "toast.post_unpublished")?;

    Ok(Redirect::back())
}
