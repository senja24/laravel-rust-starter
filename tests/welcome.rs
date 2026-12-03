use app::models::{Category, Language, Post, PostStatus, Tag, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Dates, ToSpan};
use serde_json::json;

#[laravel::test]
async fn the_welcome_page_renders(app: Application) {
    app.get("/").await.assert_ok();
}

#[laravel::test]
async fn the_welcome_page_lists_the_latest_published_posts_only(app: Application) -> laravel::Result<()> {
    let writer = create!(User::factory() {
        name: "Public Author",
        email: "secret-author@example.test",
    })
    .await?;
    let category = Category::factory().create().await?;

    let tag = create!(Tag::factory() { name: "Rust", slug: "rust" }).await?;

    // Created out of date order, so the result only matches if it is sorted by `published_at`.
    for (slug, minutes_ago) in [("oldest", 40), ("newest", 1), ("middle", 20), ("older", 30)] {
        let post = create!(Post::factory() {
            user: &writer,
            category: &category,
            slug: slug,
            language: Language::Id,
            status: PostStatus::Published,
            published_at: laravel::now().minus(minutes_ago.minutes()),
        })
        .await?;

        if slug == "middle" {
            post.tags().attach([&tag]).await?;
        }
    }
    create!(Post::factory() {
        user: &writer,
        category: &category,
        slug: "draft-post",
    })
    .await?;

    let response = app.get("/").await;
    response.assert_dont_see("secret-author@example.test");

    let page = response.assert_inertia();
    page.component("Welcome").has_count("latest_posts", 3);

    let slugs: Vec<String> = page
        .prop("latest_posts")
        .and_then(|posts| posts.as_array())
        .expect("latest_posts should be a list")
        .iter()
        .map(|post| post["slug"].as_str().unwrap_or_default().to_owned())
        .collect();
    assert!(!slugs.iter().any(|slug| slug == "draft-post"));
    assert_eq!(slugs, ["newest", "middle", "older"]);

    page.each("latest_posts", |post| {
        post.missing("user_id")
            .missing("email")
            .missing("role")
            .missing("user")
            .has("category")
            .has("title")
            .has("tags")
            .etc()
    });
    page.scope("latest_posts.1", |post| {
        post.equals("tags", json!([{ "name": "Rust", "slug": "rust" }])).etc()
    });

    Ok(())
}
