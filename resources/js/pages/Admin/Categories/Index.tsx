import { FolderIcon } from 'lucide-react';

import { adminLayout } from '@/layouts/admin-layout';
import TaxonomyIndex, { type TaxonomyCopy } from '@/components/admin/TaxonomyIndex';
import type { AdminCategoriesIndexProps } from '@/types';

const copy: TaxonomyCopy = {
    title: 'admin.categories.title',
    description: 'admin.categories.description',
    nav: 'admin.nav.categories',
    add: 'admin.categories.add',
    addDescription: 'admin.categories.add_description',
    edit: 'admin.categories.edit_title',
    editDescription: 'admin.categories.edit_description',
    searchLabel: 'admin.categories.search_label',
    searchPlaceholder: 'admin.categories.search_placeholder',
    emptyTitle: 'admin.categories.empty_title',
    emptyDescription: 'admin.categories.empty_description',
};

export default function AdminCategoriesIndex({ categories, filters }: AdminCategoriesIndexProps) {
    return (
        <TaxonomyIndex
            baseUrl="/admin/categories"
            prop="categories"
            items={categories}
            filters={filters}
            copy={copy}
            emptyIcon={FolderIcon}
        />
    );
}

AdminCategoriesIndex.layout = adminLayout({
    title: copy.title,
    breadcrumbs: [{ title: copy.nav, href: '/admin/categories' }],
});
