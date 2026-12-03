import { Head, Link, router, usePage } from '@inertiajs/react';
import { X } from 'lucide-react';

import FilterSelect from '@/components/filter-select';
import { Field } from '@/components/form-field';
import Heading from '@/components/heading';
import Pagination from '@/components/Pagination';
import TagBadge from '@/components/tag-badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import '@/i18n/namespaces/blog';
import { useT } from '@/i18n';
import PublicLayout from '@/layouts/public-layout';
import { formatDate } from '@/lib/format';
import type { BlogIndexProps } from '@/types';

type Filters = BlogIndexProps['filters'];

export default function BlogIndex({ posts, categories, tags, filters }: BlogIndexProps) {
    const t = useT();
    const { locale } = usePage().props;
    const hasFilters = Boolean(filters.category || filters.tag || filters.language);

    function applyFilter(key: keyof Filters, value: string | null) {
        const merged: Record<string, string | null> = { ...filters, [key]: value };
        const query: Record<string, string> = {};

        for (const [name, current] of Object.entries(merged)) {
            if (current) {
                query[name] = current;
            }
        }

        router.get('/blog', query, { only: ['posts', 'filters'], preserveState: true, preserveScroll: true });
    }

    return (
        <>
            <Head title={t('blog.index.title')} />
            <div className="mx-auto flex w-full max-w-5xl flex-col gap-8 px-6 py-12 lg:px-8">
                <Heading variant="large" title={t('blog.index.title')} description={t('blog.index.subtitle')} />

                <section aria-label={t('blog.filter.label')} className="flex flex-wrap items-end gap-4">
                    <Field id="filter-category" label={t('blog.filter.category')}>
                        {(control) => (
                            <FilterSelect
                                id={control.id}
                                className="w-48"
                                value={filters.category}
                                onChange={(value) => applyFilter('category', value)}
                                allLabel={t('blog.filter.all')}
                                options={categories.map((category) => ({ value: category.slug, label: category.name }))}
                            />
                        )}
                    </Field>
                    <Field id="filter-tag" label={t('blog.filter.tag')}>
                        {(control) => (
                            <FilterSelect
                                id={control.id}
                                className="w-48"
                                value={filters.tag}
                                onChange={(value) => applyFilter('tag', value)}
                                allLabel={t('blog.filter.all')}
                                options={tags.map((tag) => ({ value: tag.slug, label: tag.name }))}
                            />
                        )}
                    </Field>
                    <Field id="filter-language" label={t('blog.filter.language')}>
                        {(control) => (
                            <FilterSelect
                                id={control.id}
                                className="w-48"
                                value={filters.language}
                                onChange={(value) => applyFilter('language', value)}
                                allLabel={t('blog.filter.all')}
                                options={[
                                    { value: 'id', label: t('blog.language.id') },
                                    { value: 'en', label: t('blog.language.en') },
                                ]}
                            />
                        )}
                    </Field>
                    {hasFilters && (
                        <Button variant="ghost" asChild>
                            <Link href="/blog" prefetch preserveScroll only={['posts', 'filters']}>
                                <X aria-hidden="true" />
                                {t('blog.filter.reset')}
                            </Link>
                        </Button>
                    )}
                </section>

                {posts.data.length === 0 ? (
                    <p className="py-16 text-center text-muted-foreground">
                        {hasFilters ? t('blog.empty_filtered') : t('blog.empty')}
                    </p>
                ) : (
                    <ul className="grid gap-6 sm:grid-cols-2 lg:grid-cols-3">
                        {posts.data.map((post) => (
                            <li key={post.id} className="flex">
                                <Card className="w-full">
                                    {post.featured_image_url && (
                                        <img
                                            src={post.featured_image_url}
                                            alt={post.title}
                                            loading="lazy"
                                            className="aspect-video w-full object-cover"
                                        />
                                    )}
                                    <CardHeader>
                                        <CardDescription>
                                            <Link
                                                href={`/blog?category=${encodeURIComponent(post.category.slug)}`}
                                                prefetch
                                                only={['posts', 'filters']}
                                                className="hover:text-foreground"
                                            >
                                                {post.category.name}
                                            </Link>
                                        </CardDescription>
                                        <CardTitle>
                                            <h2>
                                                <Link
                                                    href={`/blog/${encodeURIComponent(post.slug)}`}
                                                    prefetch
                                                    className="hover:underline"
                                                >
                                                    {post.title}
                                                </Link>
                                            </h2>
                                        </CardTitle>
                                    </CardHeader>
                                    {post.excerpt && (
                                        <CardContent>
                                            <p className="text-muted-foreground">{post.excerpt}</p>
                                        </CardContent>
                                    )}
                                    <CardFooter className="mt-auto flex flex-col items-start gap-3 pb-4">
                                        {post.tags.length > 0 && (
                                            <ul className="flex flex-wrap gap-1" aria-label={t('blog.tags')}>
                                                {post.tags.map((tag) => (
                                                    <li key={tag.slug}>
                                                        <TagBadge slug={tag.slug} name={tag.name} />
                                                    </li>
                                                ))}
                                            </ul>
                                        )}
                                        <p className="flex flex-wrap gap-x-3 text-xs text-muted-foreground">
                                            <span>
                                                {t('blog.by')} {post.author_name}
                                            </span>
                                            <time dateTime={post.published_at}>
                                                {formatDate(post.published_at, locale)}
                                            </time>
                                        </p>
                                    </CardFooter>
                                </Card>
                            </li>
                        ))}
                    </ul>
                )}

                <Pagination links={posts.links} only={['posts', 'filters']} />
            </div>
        </>
    );
}

BlogIndex.layout = PublicLayout;
