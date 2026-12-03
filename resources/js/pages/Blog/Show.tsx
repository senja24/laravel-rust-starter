import { Head, Link, usePage } from '@inertiajs/react';
import { ArrowLeft, Folder } from 'lucide-react';

import RichHtml from '@/components/RichHtml';
import TagBadge from '@/components/tag-badge';
import { Separator } from '@/components/ui/separator';
import '@/i18n/namespaces/blog';
import { useT } from '@/i18n';
import PublicLayout from '@/layouts/public-layout';
import { formatDate } from '@/lib/format';
import type { BlogShowProps } from '@/types';

export default function BlogShow({ post }: BlogShowProps) {
    const t = useT();
    const { locale } = usePage().props;

    return (
        <>
            <Head title={post.title} />
            <article lang={post.language} className="mx-auto flex w-full max-w-3xl flex-col gap-8 px-6 py-12 lg:px-8">
                <Link
                    href="/blog"
                    prefetch
                    className="inline-flex w-fit items-center gap-1.5 text-sm text-muted-foreground underline-offset-4 hover:underline"
                >
                    <ArrowLeft className="size-4" aria-hidden="true" />
                    {t('blog.back')}
                </Link>
                <header className="flex flex-col gap-4">
                    <Link
                        href={`/blog?category=${encodeURIComponent(post.category.slug)}`}
                        prefetch
                        className="inline-flex w-fit items-center gap-1.5 text-sm text-muted-foreground hover:text-foreground"
                    >
                        <Folder className="size-4" aria-hidden="true" />
                        {post.category.name}
                    </Link>
                    <h1 className="text-3xl font-semibold tracking-tight sm:text-4xl">{post.title}</h1>
                    {post.excerpt && <p className="text-lg text-muted-foreground">{post.excerpt}</p>}
                    <p className="flex flex-wrap gap-x-3 text-sm text-muted-foreground">
                        <span>
                            {t('blog.by')} {post.author_name}
                        </span>
                        <time dateTime={post.published_at}>{formatDate(post.published_at, locale)}</time>
                    </p>
                </header>
                {post.featured_image_url && (
                    <img
                        src={post.featured_image_url}
                        alt={post.title}
                        className="aspect-video w-full rounded-xl object-cover"
                    />
                )}
                <RichHtml html={post.body_html} />
                {post.tags.length > 0 && (
                    <>
                        <Separator />
                        <div className="flex flex-col gap-2">
                            <h2 className="text-sm font-medium">{t('blog.tags')}</h2>
                            <ul className="flex flex-wrap gap-1">
                                {post.tags.map((tag) => (
                                    <li key={tag.slug}>
                                        <TagBadge slug={tag.slug} name={tag.name} />
                                    </li>
                                ))}
                            </ul>
                        </div>
                    </>
                )}
            </article>
        </>
    );
}

BlogShow.layout = PublicLayout;
