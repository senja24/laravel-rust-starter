use laravel::auth::policy;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::str::Str;
use laravel::time::Timestamp;

use crate::models::{Post, User};

#[model]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub posts: HasMany<Post>,
}

pub struct CategoryPolicy;

#[policy]
impl CategoryPolicy {
    pub fn view_any(user: &User) -> bool {
        user.role.can_manage_taxonomy()
    }

    pub fn create(user: &User) -> bool {
        user.role.can_manage_taxonomy()
    }

    pub fn update(user: &User, _category: &Category) -> bool {
        user.role.can_manage_taxonomy()
    }

    pub fn delete(user: &User, _category: &Category) -> bool {
        user.role.can_manage_taxonomy()
    }
}

#[factory(Category)]
pub struct CategoryFactory;

impl CategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Category> {
        let name = fake.unique().word();

        create!(Category {
            slug: name.slug(),
            name: name,
        })
    }
}
