import type { blog as idBlog } from '../id/blog';

export const blog: Record<keyof typeof idBlog, string> = {
    'blog.index.title': 'Blog',
    'blog.empty': 'No posts yet.',
    'blog.index.subtitle': 'News, notes, and stories from our team.',
    'blog.empty_filtered': 'No posts match these filters.',
    'blog.filter.label': 'Filter posts',
    'blog.filter.category': 'Category',
    'blog.filter.tag': 'Tag',
    'blog.filter.language': 'Language',
    'blog.filter.all': 'All',
    'blog.filter.reset': 'Clear filters',
    'blog.language.id': 'Bahasa Indonesia',
    'blog.language.en': 'English',
    'blog.by': 'By',
    'blog.tags': 'Tags',
    'blog.back': 'Back to blog',
    'blog.pagination.label': 'Pagination',
    'blog.pagination.prev': 'Previous',
    'blog.pagination.next': 'Next',
};
