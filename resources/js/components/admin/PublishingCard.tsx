import StatusBadge from '@/components/admin/StatusBadge';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { useT } from '@/i18n';
import { formatDate } from '@/lib/format';
import type { AdminPost, Locale } from '@/types';

export default function PublishingCard({ post, locale }: { post: AdminPost | undefined; locale: Locale }) {
    const t = useT();

    return (
        <Card>
            <CardHeader>
                <CardTitle>
                    <h2>{t('admin.posts.section.publishing')}</h2>
                </CardTitle>
            </CardHeader>
            <CardContent className="flex flex-col gap-3">
                <div className="flex items-center justify-between gap-2">
                    <span className="text-muted-foreground">{t('admin.posts.col.status')}</span>
                    <StatusBadge status={post?.status ?? 'draft'} />
                </div>
                {post ? (
                    <>
                        <div className="flex items-center justify-between gap-2">
                            <span className="text-muted-foreground">{t('admin.posts.col.author')}</span>
                            <span className="truncate font-medium">{post.author_name}</span>
                        </div>
                        {post.published_at && (
                            <div className="flex items-center justify-between gap-2">
                                <span className="text-muted-foreground">{t('admin.posts.published_at')}</span>
                                <span>{formatDate(post.published_at, locale)}</span>
                            </div>
                        )}
                        <div className="flex items-center justify-between gap-2">
                            <span className="text-muted-foreground">{t('admin.posts.col.updated')}</span>
                            <span>{formatDate(post.updated_at, locale)}</span>
                        </div>
                    </>
                ) : (
                    <p className="text-muted-foreground">{t('admin.posts.new_hint')}</p>
                )}
                {post?.status === 'draft' && <p className="text-muted-foreground">{t('admin.posts.draft_hint')}</p>}
            </CardContent>
        </Card>
    );
}
