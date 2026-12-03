use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::http::resources::{PostDetail, PostSummary, Taxonomy};
use crate::models::{Category, Language, Post, PostStatus, Tag};

#[laravel::query]
#[derive(Serialize)]
pub struct BlogFilters {
    #[validate(max_length(255))]
    pub category: Option<String>,
    #[validate(max_length(255))]
    pub tag: Option<String>,
    pub language: Option<Language>,
}

pub async fn index(Query(filters): Query<BlogFilters>) -> laravel::Result<Page> {
    let posts = Post::query()
        .filter(Post::is_published())
        .filter(Post::published_at.is_not_null())
        .filter(
            filters
                .category
                .as_deref()
                .map(|slug| Post::category.exists_where(Category::slug.eq(slug))),
        )
        .filter(
            filters
                .tag
                .as_deref()
                .map(|slug| Post::tags.exists_where(Tag::slug.eq(slug))),
        )
        .filter(filters.language.map(|language| Post::language.eq(language)))
        .with((Post::user, Post::category, Post::tags))
        .order_by(Post::published_at.desc())
        .order_by(Post::id.desc())
        .paginate(9)
        .await?
        .appends(&filters)
        .map(|post| PostSummary::from_post(&post));

    // Lazy: the filter dropdowns only change on a full visit, so partial reloads skip these queries.
    let categories = inertia::lazy(async || {
        Ok::<_, laravel::Error>(
            Category::query()
                .order_by(Category::name)
                .get()
                .await?
                .into_iter()
                .map(Taxonomy::from)
                .collect::<Vec<_>>(),
        )
    });
    let tags = inertia::lazy(async || {
        Ok::<_, laravel::Error>(
            Tag::query()
                .order_by(Tag::name)
                .get()
                .await?
                .into_iter()
                .map(Taxonomy::from)
                .collect::<Vec<_>>(),
        )
    });

    Ok(inertia::render(
        "Blog/Index",
        props! { posts, categories => categories, tags => tags, filters },
    ))
}

pub async fn show(mut post: Post) -> laravel::Result<Page> {
    laravel::abort_if(post.status != PostStatus::Published || post.published_at.is_none(), 404)?;

    post.load((Post::user, Post::category, Post::tags)).await?;

    let mut meta = Head::new().title(&post.title);
    if let Some(excerpt) = &post.excerpt {
        meta = meta.description(excerpt);
    }
    head::merge(meta);

    let post = PostDetail::from_post(&post);

    Ok(inertia::render("Blog/Show", props! { post }))
}
