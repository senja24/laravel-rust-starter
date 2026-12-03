use laravel::auth::policy;
use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::str::Str;
use laravel::time::Timestamp;

use crate::models::{Post, User};

#[model]
pub struct Tag {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub posts: BelongsToMany<Post>,
}

pub struct TagPolicy;

#[policy]
impl TagPolicy {
    pub fn view_any(user: &User) -> bool {
        user.role.can_manage_taxonomy()
    }

    pub fn create(user: &User) -> bool {
        user.role.can_manage_taxonomy()
    }

    pub fn update(user: &User, _tag: &Tag) -> bool {
        user.role.can_manage_taxonomy()
    }

    pub fn delete(user: &User, _tag: &Tag) -> bool {
        user.role.can_manage_taxonomy()
    }
}

#[factory(Tag)]
pub struct TagFactory;

impl TagFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Tag> {
        let name = fake.unique().word();

        create!(Tag {
            slug: name.slug(),
            name: name,
        })
    }
}
