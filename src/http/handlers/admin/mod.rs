use serde::Serialize;

pub mod categories;
pub mod dashboard;
pub mod posts;
pub mod tags;
pub mod users;

#[laravel::query]
#[derive(Serialize)]
pub struct TaxonomyFilters {
    #[validate(max_length(100))]
    pub search: Option<String>,
}
