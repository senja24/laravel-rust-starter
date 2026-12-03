use laravel::auth::policy;
use laravel::db::Condition;
use laravel::model::{BelongsTo, BelongsToMany, Changes, Draft, Faker, Hooks, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Category, Role, Tag, User};
use crate::support::html::sanitize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    Id,
    En,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum PostStatus {
    Draft,
    Published,
}

#[model(hooks)]
pub struct Post {
    pub id: i64,
    pub user_id: i64,
    pub category_id: i64,
    pub title: String,
    pub slug: String,
    pub excerpt: Option<String>,
    pub body_html: String,
    #[default]
    pub language: Language,
    #[default]
    pub status: PostStatus,
    pub published_at: Option<Timestamp>,
    pub featured_image_path: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub category: BelongsTo<Category>,
    #[belongs_to_many]
    pub tags: BelongsToMany<Tag>,
}

impl Post {
    pub fn is_published() -> Condition {
        Post::status.eq(PostStatus::Published)
    }
}

impl Hooks for Post {
    async fn creating(post: &mut Draft<Self>) -> laravel::Result<()> {
        if let Some(clean) = post.get(Post::body_html).map(|html| sanitize(html)) {
            post.set(Post::body_html, clean);
        }

        Ok(())
    }

    async fn updating(&mut self, changes: &Changes<Self>) -> laravel::Result<()> {
        if changes.has(Post::body_html) {
            self.body_html = sanitize(&self.body_html);
        }

        Ok(())
    }
}

pub struct PostPolicy;

#[policy]
impl PostPolicy {
    pub fn view_any(user: &User) -> bool {
        user.role.can_write_posts()
    }

    pub fn create(user: &User) -> bool {
        user.role.can_write_posts()
    }

    pub fn update(user: &User, post: &Post) -> bool {
        user.role.can_edit_any_post() || Self::is_own_draft(user, post)
    }

    pub fn delete(user: &User, post: &Post) -> bool {
        user.role.can_edit_any_post() || Self::is_own_draft(user, post)
    }

    pub fn publish(user: &User, _post: &Post) -> bool {
        user.role.can_publish()
    }
}

impl PostPolicy {
    fn is_own_draft(user: &User, post: &Post) -> bool {
        user.role == Role::Writer && post.user_id == user.id && post.status == PostStatus::Draft
    }
}

#[factory(Post)]
pub struct PostFactory;

impl PostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Post> {
        create!(Post {
            user: User::factory(),
            category: Category::factory(),
            title: fake.sentence(),
            slug: fake.unique().slug(),
            body_html: format!("<p>{}</p>", fake.paragraph()),
        })
    }

    pub fn published(self) -> Self {
        self.state(|post, _| post.status(PostStatus::Published).published_at(laravel::now()))
    }
}
