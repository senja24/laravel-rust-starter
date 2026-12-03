import { Link, usePage } from '@inertiajs/react';
import { ArrowRight, Folder } from 'lucide-react';

import LanguageBadge from '@/components/language-badge';
import Section from '@/components/landing/Section';
import { Badge } from '@/components/ui/badge';
import { Card, CardContent } from '@/components/ui/card';
import { useT } from '@/i18n';
import { formatDate } from '@/lib/format';
import type { PostSummary } from '@/types';

export default function LatestPosts({ posts }: { posts: PostSummary[] }) {
    const t = useT();
    const { locale } = usePage().props;

    if (posts.length === 0) {
        return null;
    }

    return (
        <Section
            id="blog"
            title={t('landing.blog.title')}
            subtitle={t('landing.blog.subtitle')}
            action={
                <Link
                    href="/blog"
                    prefetch
                    className="inline-flex items-center gap-1.5 text-sm font-medium text-[#f53003] underline underline-offset-4 dark:text-[#FF4433]"
                >
                    {t('landing.blog.view_all')}
                    <ArrowRight className="size-4" aria-hidden="true" />
                </Link>
            }
        >
            <ul className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                {posts.map((post) => (
                    <li key={post.id} className="flex">
                        <article className="flex w-full">
                            <Card className="w-full [--card-spacing:--spacing(6)]">
                                {post.featured_image_url && (
                                    <img
                                        src={post.featured_image_url}
                                        alt=""
                                        width={640}
                                        height={360}
                                        loading="lazy"
                                        className="aspect-video w-full object-cover"
                                    />
                                )}
                                <CardContent className="flex flex-1 flex-col gap-3">
                                    <div className="flex flex-wrap items-center gap-2">
                                        <Badge variant="secondary" icon={Folder}>
                                            {post.category.name}
                                        </Badge>
                                        <LanguageBadge language={post.language} />
                                    </div>
                                    <h3 className="text-base font-medium text-balance">
                                        <Link
                                            href={`/blog/${encodeURIComponent(post.slug)}`}
                                            prefetch
                                            className="hover:underline"
                                        >
                                            {post.title}
                                        </Link>
                                    </h3>
                                    {post.excerpt && (
                                        <p className="line-clamp-3 text-sm text-muted-foreground">{post.excerpt}</p>
                                    )}
                                    <time
                                        dateTime={post.published_at}
                                        className="mt-auto pt-2 text-xs text-muted-foreground"
                                    >
                                        {formatDate(post.published_at, locale)}
                                    </time>
                                </CardContent>
                            </Card>
                        </article>
                    </li>
                ))}
            </ul>
        </Section>
    );
}
