import PageHeader from '@/components/admin/PageHeader';
import PostForm from '@/components/admin/PostForm';
import RichHtml from '@/components/RichHtml';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { useT } from '@/i18n';
import AdminLayout from '@/layouts/admin-layout';
import type { AdminPostsEditProps } from '@/types';

export default function AdminPostsEdit({ post, categories, tags }: AdminPostsEditProps) {
    const t = useT();
    const breadcrumbs = [
        { title: t('admin.nav.posts'), href: '/admin/posts' },
        { title: t('admin.posts.edit_title'), href: '#' },
    ];

    return (
        <AdminLayout title={t('admin.posts.edit_title')} breadcrumbs={breadcrumbs}>
            <PageHeader
                title={t('admin.posts.edit_title')}
                description={t('admin.posts.edit_description')}
                back={{ href: '/admin/posts', label: t('admin.posts.back') }}
            />
            <PostForm key={post.id} post={post} categories={categories} tags={tags} />
            {(post.body_html ?? '') !== '' && (
                <Card>
                    <CardHeader>
                        <CardTitle>
                            <h2>{t('admin.posts.preview')}</h2>
                        </CardTitle>
                    </CardHeader>
                    <CardContent>
                        {/* Server-sanitized HTML from props only, never the live editor value. */}
                        <RichHtml html={post.body_html ?? ''} />
                    </CardContent>
                </Card>
            )}
        </AdminLayout>
    );
}
