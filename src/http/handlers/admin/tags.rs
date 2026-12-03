use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::http::handlers::admin::TaxonomyFilters;
use crate::models::{Tag, TagPolicy, User};

#[laravel::input(fills = Tag)]
#[validate(authorize(TagPolicy::create))]
pub struct StoreTag {
    #[validate(required, max_length(255), unique(Tag::name))]
    pub name: String,
    #[validate(required, max_length(255), lowercase, alpha_dash, ascii, unique(Tag::slug))]
    pub slug: String,
}

#[laravel::input(fills = Tag)]
#[validate(authorize(TagPolicy::update, route("tag")))]
pub struct UpdateTag {
    #[validate(required, max_length(255), unique(Tag::name, ignore = route("tag")))]
    pub name: String,
    #[validate(
        required,
        max_length(255),
        lowercase,
        alpha_dash,
        ascii,
        unique(Tag::slug, ignore = route("tag"))
    )]
    pub slug: String,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<TaxonomyFilters>,
) -> laravel::Result<Page> {
    user.authorize(TagPolicy::view_any, ()).await?;

    let tags = Tag::query()
        .filter(filters.search.as_deref().map(|search| Tag::name.contains(search)))
        .with_count(Tag::posts)
        .order_by(Tag::name)
        .order_by(Tag::id)
        .paginate(15)
        .await?
        .appends(&filters);

    Ok(inertia::render("Admin/Tags/Index", props! { tags, filters }))
}

pub async fn store(Valid(input): Valid<StoreTag>) -> laravel::Result<Redirect> {
    create!(Tag { ..input }).await?;

    inertia::flash("toast", "toast.tag_saved")?;

    Ok(Redirect::back())
}

pub async fn update(mut tag: Tag, Valid(input): Valid<UpdateTag>) -> laravel::Result<Redirect> {
    update!(tag { ..input }).await?;

    inertia::flash("toast", "toast.tag_saved")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, tag: Tag) -> laravel::Result<Redirect> {
    user.authorize(TagPolicy::delete, &tag).await?;

    tag.delete().await?;

    inertia::flash("toast", "toast.tag_deleted")?;

    Ok(redirect!(index))
}
