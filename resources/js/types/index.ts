import type { LucideIcon } from 'lucide-react';

export type Locale = 'id' | 'en';
export type Appearance = 'light' | 'dark' | 'system';
export type Role = 'admin' | 'editor' | 'writer' | 'member';
export type Can = {
    access_admin: boolean;
    write_posts: boolean;
    edit_any_post: boolean;
    publish: boolean;
    manage_taxonomy: boolean;
    manage_users: boolean;
};
export type AuthUser = { id: number; name: string; email: string; role: Role; can: Can };
export type SharedProps = {
    name: string;
    status: string | null;
    locale: Locale;
    appearance: Appearance;
    auth: { user: AuthUser | null };
};
export type Timestamp = string;
export type Category = {
    id: number;
    name: string;
    slug: string;
    created_at: Timestamp;
    updated_at: Timestamp;
    posts_count?: number;
};
export type Tag = Category;
export type AdminPost = {
    id: number;
    user_id: number;
    category_id: number;
    title: string;
    slug: string;
    excerpt: string | null;
    body_html?: string;
    language: Locale;
    status: 'draft' | 'published';
    published_at: Timestamp | null;
    featured_image_url: string | null;
    created_at: Timestamp;
    updated_at: Timestamp;
    author_name: string;
    category?: Category;
    tags?: Tag[];
    can: { update: boolean; delete: boolean; publish: boolean };
};
export type PostSummary = {
    id: number;
    title: string;
    slug: string;
    excerpt: string | null;
    language: Locale;
    published_at: Timestamp;
    featured_image_url: string | null;
    author_name: string;
    category: { name: string; slug: string };
    tags: { name: string; slug: string }[];
};
export type PostDetail = PostSummary & { body_html: string };
export type AdminUser = {
    id: number;
    name: string;
    email: string;
    role: Role;
    created_at: Timestamp;
    posts_count: number;
    two_factor_enabled: boolean;
    passkeys_count: number;
    email_restore_pending: boolean;
};
export type PageLink = { url: string | null; label: string; page?: number; active: boolean };
export type Paginator<T> = {
    data: T[];
    links: PageLink[];
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
    from: number | null;
    to: number | null;
    next_page_url: string | null;
    prev_page_url: string | null;
};

export type NavItem = { title: string; href: string; icon?: LucideIcon | null; exact?: boolean; children?: NavItem[] };
export type BreadcrumbItem = { title: string; href: string };

export type WelcomeProps = { latest_posts: PostSummary[] };
export type BlogIndexProps = {
    posts: Paginator<PostSummary>;
    categories: Category[];
    tags: Tag[];
    filters: { category: string | null; tag: string | null; language: Locale | null };
};
export type BlogShowProps = { post: PostDetail };
export type AdminDashboardProps = {
    stats: {
        posts: number;
        published: number;
        drafts: number;
        categories?: number;
        tags?: number;
        users?: number;
    };
    recent_posts: AdminPost[];
};
export type AdminPostsIndexProps = {
    posts: Paginator<AdminPost>;
    filters: { search: string | null; status: AdminPost['status'] | null; language: Locale | null };
};
export type AdminPostsCreateProps = { categories: Category[]; tags: Tag[] };
export type AdminPostsEditProps = { post: AdminPost; categories: Category[]; tags: Tag[] };
export type TaxonomyFilters = { search: string | null };
export type AdminCategoriesIndexProps = { categories: Paginator<Category>; filters: TaxonomyFilters };
export type AdminTagsIndexProps = { tags: Paginator<Tag>; filters: TaxonomyFilters };
export type AdminUsersIndexProps = {
    users: Paginator<AdminUser>;
    filters: { search: string | null };
    actor_two_factor: boolean;
};
export type AdminUsersEditProps = { user: AdminUser; roles: Role[]; actor_two_factor: boolean };

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: SharedProps;
    }
}
