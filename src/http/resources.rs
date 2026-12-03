use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Can, Category, Language, Post, PostStatus, Role, Tag, User};
use crate::support::visible_text;

#[derive(Serialize)]
pub struct AuthUser {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub role: Role,
    pub can: Can,
}

impl From<User> for AuthUser {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            name: user.name,
            email: user.email,
            role: user.role,
            can: user.role.can(),
        }
    }
}

#[derive(Serialize)]
pub struct Taxonomy {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl From<Category> for Taxonomy {
    fn from(category: Category) -> Self {
        Self {
            id: category.id,
            name: category.name,
            slug: category.slug,
            created_at: category.created_at,
            updated_at: category.updated_at,
        }
    }
}

impl From<Tag> for Taxonomy {
    fn from(tag: Tag) -> Self {
        Self {
            id: tag.id,
            name: tag.name,
            slug: tag.slug,
            created_at: tag.created_at,
            updated_at: tag.updated_at,
        }
    }
}

#[derive(Serialize)]
pub struct Term {
    pub name: String,
    pub slug: String,
}

#[derive(Serialize)]
pub struct PostSummary {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub excerpt: Option<String>,
    pub language: Language,
    pub published_at: Timestamp,
    pub featured_image_url: Option<String>,
    pub author_name: String,
    pub category: Term,
    pub tags: Vec<Term>,
}

impl PostSummary {
    /// Expects `user`, `category` and `tags` to be loaded...
    pub fn from_post(post: &Post) -> Self {
        Self {
            id: post.id,
            title: post.title.clone(),
            slug: post.slug.clone(),
            excerpt: post.excerpt.clone(),
            language: post.language,
            published_at: post.published_at.unwrap_or(post.created_at),
            featured_image_url: featured_image_url(post),
            author_name: post.user.name.clone(),
            category: Term {
                name: post.category.name.clone(),
                slug: post.category.slug.clone(),
            },
            tags: post
                .tags
                .iter()
                .map(|tag| Term {
                    name: tag.name.clone(),
                    slug: tag.slug.clone(),
                })
                .collect(),
        }
    }
}

#[derive(Serialize)]
pub struct PostDetail {
    #[serde(flatten)]
    pub summary: PostSummary,
    pub body_html: String,
}

impl PostDetail {
    pub fn from_post(post: &Post) -> Self {
        Self {
            summary: PostSummary::from_post(post),
            body_html: post.body_html.clone(),
        }
    }
}

#[derive(Clone, Copy, Default, Serialize)]
pub struct PostAbilities {
    pub update: bool,
    pub delete: bool,
    pub publish: bool,
}

#[derive(Serialize)]
pub struct AdminPost {
    pub id: i64,
    pub user_id: i64,
    pub category_id: i64,
    pub title: String,
    pub slug: String,
    pub excerpt: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body_html: Option<String>,
    pub language: Language,
    pub status: PostStatus,
    pub published_at: Option<Timestamp>,
    pub featured_image_url: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub author_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<Taxonomy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<Taxonomy>>,
    pub can: PostAbilities,
}

impl AdminPost {
    /// Expects `user` to be loaded; `category` and `tags` are included only when loaded...
    pub fn from_post(post: Post, can: PostAbilities) -> Self {
        Self {
            featured_image_url: featured_image_url(&post),
            author_name: post.user.name.clone(),
            category: post.category.try_loaded().cloned().map(Taxonomy::from),
            tags: post
                .tags
                .try_loaded()
                .map(|tags| tags.iter().cloned().map(Taxonomy::from).collect()),
            id: post.id,
            user_id: post.user_id,
            category_id: post.category_id,
            title: post.title,
            slug: post.slug,
            excerpt: post.excerpt,
            body_html: Some(post.body_html),
            language: post.language,
            status: post.status,
            published_at: post.published_at,
            created_at: post.created_at,
            updated_at: post.updated_at,
            can,
        }
    }
}

#[derive(Serialize)]
pub struct DashboardStats {
    pub posts: u64,
    pub published: u64,
    pub drafts: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub categories: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub users: Option<u64>,
}

#[derive(Serialize)]
pub struct AdminUser {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub role: Role,
    pub created_at: Timestamp,
    pub posts_count: u64,
    /// Whether two-factor is on and how many passkeys the user has: only the facts an admin needs
    /// to decide on a reset, never the secret, codes or credentials.
    pub two_factor_enabled: bool,
    pub passkeys_count: u64,
    /// Whether the user can still undo an email change; a two-factor reset waits until they have.
    pub email_restore_pending: bool,
}

impl AdminUser {
    /// Expects the `posts` and `passkeys` counts to be loaded...
    pub fn from_user(user: User, email_restore_pending: bool) -> Self {
        Self {
            email_restore_pending,
            posts_count: user.posts.count(),
            two_factor_enabled: user.has_two_factor(),
            passkeys_count: user.passkeys.count(),
            id: user.id,
            // Rows from before names were cleaned on input may still hold hidden characters.
            name: visible_text(&user.name),
            email: user.email,
            role: user.role,
            created_at: user.created_at,
        }
    }
}

fn featured_image_url(post: &Post) -> Option<String> {
    post.featured_image_path.as_ref().map(|path| format!("/storage/{path}"))
}
