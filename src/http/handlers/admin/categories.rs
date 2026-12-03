use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::http::handlers::admin::TaxonomyFilters;
use crate::models::{Category, CategoryPolicy, Post, User};

#[laravel::input(fills = Category)]
#[validate(authorize(CategoryPolicy::create))]
pub struct StoreCategory {
    #[validate(required, max_length(255), unique(Category::name))]
    pub name: String,
    #[validate(required, max_length(255), lowercase, alpha_dash, ascii, unique(Category::slug))]
    pub slug: String,
}

#[laravel::input(fills = Category)]
#[validate(authorize(CategoryPolicy::update, route("category")))]
pub struct UpdateCategory {
    #[validate(required, max_length(255), unique(Category::name, ignore = route("category")))]
    pub name: String,
    #[validate(
        required,
        max_length(255),
        lowercase,
        alpha_dash,
        ascii,
        unique(Category::slug, ignore = route("category"))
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
