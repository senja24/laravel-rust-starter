import { TagIcon } from 'lucide-react';

import { adminLayout } from '@/layouts/admin-layout';
import TaxonomyIndex, { type TaxonomyCopy } from '@/components/admin/TaxonomyIndex';
import type { AdminTagsIndexProps } from '@/types';

const copy: TaxonomyCopy = {
    title: 'admin.tags.title',
    description: 'admin.tags.description',
    nav: 'admin.nav.tags',
    add: 'admin.tags.add',
    addDescription: 'admin.tags.add_description',
    edit: 'admin.tags.edit_title',
    editDescription: 'admin.tags.edit_description',
    searchLabel: 'admin.tags.search_label',
    searchPlaceholder: 'admin.tags.search_placeholder',
    emptyTitle: 'admin.tags.empty_title',
    emptyDescription: 'admin.tags.empty_description',
};

export default function AdminTagsIndex({ tags, filters }: AdminTagsIndexProps) {
    return (
        <TaxonomyIndex
            baseUrl="/admin/tags"
            prop="tags"
            items={tags}
            filters={filters}
            copy={copy}
            emptyIcon={TagIcon}
        />
    );
}

AdminTagsIndex.layout = adminLayout({
    title: copy.title,
    breadcrumbs: [{ title: copy.nav, href: '/admin/tags' }],
});
