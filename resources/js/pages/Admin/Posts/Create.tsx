import PageHeader from '@/components/admin/PageHeader';
import PostForm from '@/components/admin/PostForm';
import { useT } from '@/i18n';
import AdminLayout from '@/layouts/admin-layout';
import type { AdminPostsCreateProps } from '@/types';

export default function AdminPostsCreate({ categories, tags }: AdminPostsCreateProps) {
    const t = useT();
    const breadcrumbs = [
        { title: t('admin.nav.posts'), href: '/admin/posts' },
        { title: t('admin.posts.new'), href: '#' },
    ];

    return (
        <AdminLayout title={t('admin.posts.create_title')} breadcrumbs={breadcrumbs}>
            <PageHeader
                title={t('admin.posts.create_title')}
                description={t('admin.posts.create_description')}
                back={{ href: '/admin/posts', label: t('admin.posts.back') }}
            />
            <PostForm categories={categories} tags={tags} />
        </AdminLayout>
    );
}
