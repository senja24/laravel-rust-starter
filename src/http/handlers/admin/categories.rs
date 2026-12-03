use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::http::handlers::admin::TaxonomyFilters;
use crate::models::{Category, CategoryPolicy, Post, User};

#[laravel::input(fills = Category)]
#[validate(authorize(CategoryPolicy::create))]
pub struct StoreCategory {
    #[validate(
        required.message("validation.required|attribute=:attribute"),
        max_length(255).message("validation.max_length|attribute=:attribute|max=:max"),
        unique(Category::name).message("validation.unique|attribute=:attribute"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.name",
    )]
    pub name: String,
    #[validate(
        required.message("validation.required|attribute=:attribute"),
        max_length(255).message("validation.max_length|attribute=:attribute|max=:max"),
        lowercase.message("validation.lowercase|attribute=:attribute"),
        alpha_dash.message("validation.alpha_dash|attribute=:attribute"),
        ascii.message("validation.ascii|attribute=:attribute"),
        unique(Category::slug).message("validation.unique|attribute=:attribute"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.slug",
    )]
    pub slug: String,
}

#[laravel::input(fills = Category)]
#[validate(authorize(CategoryPolicy::update, route("category")))]
pub struct UpdateCategory {
    #[validate(
        required.message("validation.required|attribute=:attribute"),
        max_length(255).message("validation.max_length|attribute=:attribute|max=:max"),
        unique(Category::name, ignore = route("category")).message("validation.unique|attribute=:attribute"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.name",
    )]
    pub name: String,
    #[validate(
        required.message("validation.required|attribute=:attribute"),
        max_length(255).message("validation.max_length|attribute=:attribute|max=:max"),
        lowercase.message("validation.lowercase|attribute=:attribute"),
        alpha_dash.message("validation.alpha_dash|attribute=:attribute"),
        ascii.message("validation.ascii|attribute=:attribute"),
        unique(Category::slug, ignore = route("category")).message("validation.unique|attribute=:attribute"),
        invalid = "validation.invalid|attribute=:attribute",
        label = "attribute.slug",
    )]
    pub slug: String,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<TaxonomyFilters>,
) -> laravel::Result<Page> {
    user.authorize(CategoryPolicy::view_any, ()).await?;

    let categories = Category::query()
        .filter(filters.search.as_deref().map(|search| Category::name.contains(search)))
        .with_count(Category::posts)
        .order_by(Category::name)
        .order_by(Category::id)
        .paginate(15)
        .await?
        .appends(&filters);

    Ok(inertia::render(
        "Admin/Categories/Index",
        props! { categories, filters },
    ))
}

pub async fn store(Valid(input): Valid<StoreCategory>) -> laravel::Result<Redirect> {
    create!(Category { ..input }).await?;

    inertia::flash("toast", "toast.category_saved")?;

    Ok(Redirect::back())
}

pub async fn update(mut category: Category, Valid(input): Valid<UpdateCategory>) -> laravel::Result<Redirect> {
    update!(category { ..input }).await?;

    inertia::flash("toast", "toast.category_saved")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, category: Category) -> laravel::Result<Redirect> {
    user.authorize(CategoryPolicy::delete, &category).await?;

    if Post::query().filter(Post::category_id.eq(category.id)).exists().await? {
        inertia::flash("toast", "toast.category_in_use")?;

        return Ok(Redirect::back());
    }

    category.delete().await?;

    inertia::flash("toast", "toast.category_deleted")?;

    Ok(redirect!(index))
}
