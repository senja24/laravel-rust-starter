pub mod published;

use laravel::db;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::Serialize;

use crate::actions::posts::{delete_image, store_image};
use crate::http::resources::{AdminPost, PostAbilities};
use crate::models::{Category, Language, Post, PostPolicy, PostStatus, Tag, User};

#[laravel::input(fills = Post)]
#[validate(authorize(PostPolicy::create))]
pub struct StorePost {
    #[validate(
        required.message("validation.required|attribute=:attribute"),
        max_length(255).message("validation.max_length|attribute=:attribute|max=:max"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.title",
    )]
    pub title: String,
    #[validate(
        required.message("validation.required|attribute=:attribute"),
        max_length(255).message("validation.max_length|attribute=:attribute|max=:max"),
        lowercase.message("validation.lowercase|attribute=:attribute"),
        alpha_dash.message("validation.alpha_dash|attribute=:attribute"),
        ascii.message("validation.ascii|attribute=:attribute"),
        unique(Post::slug).message("validation.unique|attribute=:attribute"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.slug",
    )]
    pub slug: String,
    #[validate(
        max_length(300).message("validation.max_length|attribute=:attribute|max=:max"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.excerpt",
    )]
    pub excerpt: Option<String>,
    #[validate(
        required.message("validation.required|attribute=:attribute"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.language",
    )]
    pub language: Language,
    #[validate(
        required.message("validation.required|attribute=:attribute"),
        exists(Category::id).message("validation.exists|attribute=:attribute"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.category_id",
    )]
    pub category_id: i64,
    #[fill(skip)]
    #[serde(default)]
    #[validate(
        bail,
        max_items(20).message("validation.max_items|attribute=:attribute|max=:max"),
        distinct.message("validation.distinct|attribute=:attribute"),
        each(exists(Tag::id).message("validation.exists|attribute=:attribute"))
            .label("attribute.tag")
            .invalid("validation.invalid|attribute=:attribute"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.tag_ids",
    )]
    pub tag_ids: Vec<i64>,
    #[validate(
        required.message("validation.required|attribute=:attribute"),
        max_length(200000).message("validation.max_length|attribute=:attribute|max=:max"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.body_html",
    )]
    pub body_html: String,
    #[fill(skip)]
    #[validate(
        image.message("validation.image|attribute=:attribute"),
        mimes("image/jpeg", "image/png", "image/webp").message("validation.mimes|attribute=:attribute|values=:values"),
        max_kilobytes(2048).message("validation.max_kilobytes|attribute=:attribute|max=:max"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.featured_image",
    )]
    pub featured_image: Option<UploadedFile>,
    #[fill(skip)]
    #[serde(default)]
    #[validate(invalid = "validation.invalid|attribute=attribute.remove_featured_image")]
    pub remove_featured_image: bool,
}

#[laravel::input(fills = Post)]
#[validate(authorize(PostPolicy::update, route("post")))]
pub struct UpdatePost {
    #[validate(
        required.message("validation.required|attribute=:attribute"),
        max_length(255).message("validation.max_length|attribute=:attribute|max=:max"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.title",
    )]
    pub title: String,
    #[validate(
        required.message("validation.required|attribute=:attribute"),
        max_length(255).message("validation.max_length|attribute=:attribute|max=:max"),
        lowercase.message("validation.lowercase|attribute=:attribute"),
        alpha_dash.message("validation.alpha_dash|attribute=:attribute"),
        ascii.message("validation.ascii|attribute=:attribute"),
        unique(Post::slug, ignore = route("post")).message("validation.unique|attribute=:attribute"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.slug",
    )]
    pub slug: String,
    #[validate(
        max_length(300).message("validation.max_length|attribute=:attribute|max=:max"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.excerpt",
    )]
    pub excerpt: Option<String>,
    #[validate(
        required.message("validation.required|attribute=:attribute"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.language",
    )]
    pub language: Language,
    #[validate(
        required.message("validation.required|attribute=:attribute"),
        exists(Category::id).message("validation.exists|attribute=:attribute"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.category_id",
    )]
    pub category_id: i64,
    #[fill(skip)]
    #[serde(default)]
    #[validate(
        bail,
        max_items(20).message("validation.max_items|attribute=:attribute|max=:max"),
        distinct.message("validation.distinct|attribute=:attribute"),
        each(exists(Tag::id).message("validation.exists|attribute=:attribute"))
            .label("attribute.tag")
            .invalid("validation.invalid|attribute=:attribute"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.tag_ids",
    )]
    pub tag_ids: Vec<i64>,
    #[validate(
        required.message("validation.required|attribute=:attribute"),
        max_length(200000).message("validation.max_length|attribute=:attribute|max=:max"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.body_html",
    )]
    pub body_html: String,
    #[fill(skip)]
    #[validate(
        image.message("validation.image|attribute=:attribute"),
        mimes("image/jpeg", "image/png", "image/webp").message("validation.mimes|attribute=:attribute|values=:values"),
        max_kilobytes(2048).message("validation.max_kilobytes|attribute=:attribute|max=:max"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.featured_image",
    )]
    pub featured_image: Option<UploadedFile>,
    #[fill(skip)]
    #[serde(default)]
    #[validate(invalid = "validation.invalid|attribute=attribute.remove_featured_image")]
    pub remove_featured_image: bool,
}

#[laravel::query]
#[derive(Serialize)]
pub struct PostFilters {
    #[validate(max_length(100))]
    pub search: Option<String>,
    pub status: Option<PostStatus>,
    pub language: Option<Language>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<PostFilters>,
) -> laravel::Result<Page> {
    user.authorize(PostPolicy::view_any, ()).await?;

    let posts = Post::query()
        .filter(user.role.sees_only_own_posts().then(|| Post::user_id.eq(user.id)))
        .filter(filters.search.as_deref().map(|search| Post::title.contains(search)))
        .filter(filters.status.map(|status| Post::status.eq(status)))
        .filter(filters.language.map(|language| Post::language.eq(language)))
        .with((Post::user, Post::category))
        .order_by(Post::updated_at.desc())
        .order_by(Post::id.desc())
        .paginate(15)
        .await?
        .appends(&filters);

    let mut abilities = Vec::with_capacity(posts.items().len());
    for post in posts.items() {
        abilities.push(abilities_for(&user, post).await?);
    }
    let mut abilities = abilities.into_iter();
    let posts = posts.map(|post| AdminPost {
        body_html: None,
        ..AdminPost::from_post(post, abilities.next().unwrap_or_default())
    });

    Ok(inertia::render("Admin/Posts/Index", props! { posts, filters }))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(PostPolicy::create, ()).await?;

    let (categories, tags) = taxonomy().await?;

    Ok(inertia::render("Admin/Posts/Create", props! { categories, tags }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StorePost>,
) -> laravel::Result<Redirect> {
    let featured_image_path = match &input.featured_image {
        Some(file) => Some(store_image(file).await?),
        None => None,
    };

    db::transaction(async |_| {
        let post = create!(Post {
            user: &user,
            featured_image_path: featured_image_path,
            ..&input
        })
        .await?;

        post.tags().attach(&input.tag_ids).await?;

        Ok(())
    })
    .await?;

    inertia::flash("toast", "toast.post_saved")?;

    Ok(redirect!(index))
}

pub async fn edit(Authenticated(user): Authenticated<User>, mut post: Post) -> laravel::Result<Page> {
    user.authorize(PostPolicy::update, &post).await?;

    post.load((Post::user, Post::category, Post::tags)).await?;
    let can = abilities_for(&user, &post).await?;
    let post = AdminPost::from_post(post, can);
    let (categories, tags) = taxonomy().await?;

    Ok(inertia::render("Admin/Posts/Edit", props! { post, categories, tags }))
}

pub async fn update(mut post: Post, Valid(input): Valid<UpdatePost>) -> laravel::Result<Redirect> {
    let old_path = post.featured_image_path.clone();

    let featured_image_path = if let Some(file) = &input.featured_image {
        Some(store_image(file).await?)
    } else if input.remove_featured_image {
        None
    } else {
        old_path.clone()
    };

    db::transaction(async |_| {
        update!(post {
            featured_image_path: featured_image_path,
            ..&input
        })
        .await?;

        post.tags().sync(&input.tag_ids).await?;

        Ok(())
    })
    .await?;

    if post.featured_image_path != old_path {
        delete_image(old_path.as_deref()).await;
    }

    inertia::flash("toast", "toast.post_saved")?;

    Ok(redirect!(index))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, post: Post) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::delete, &post).await?;

    let path = post.featured_image_path.clone();

    post.delete().await?;
    delete_image(path.as_deref()).await;

    inertia::flash("toast", "toast.post_deleted")?;

    Ok(redirect!(index))
}

pub(super) async fn abilities_for(user: &User, post: &Post) -> laravel::Result<PostAbilities> {
    Ok(PostAbilities {
        update: user.can(PostPolicy::update, post).await?,
        delete: user.can(PostPolicy::delete, post).await?,
        publish: user.can(PostPolicy::publish, post).await?,
    })
}

async fn taxonomy() -> laravel::Result<(Vec<Category>, Vec<Tag>)> {
    let categories = Category::query().order_by(Category::name).get().await?;
    let tags = Tag::query().order_by(Tag::name).get().await?;

    Ok((categories, tags))
}
