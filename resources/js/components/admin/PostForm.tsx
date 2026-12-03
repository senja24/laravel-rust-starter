import { Link, useForm, usePage } from '@inertiajs/react';
import { SaveIcon, XIcon } from 'lucide-react';
import { lazy, Suspense, useState, type FormEvent } from 'react';

import ImageField from '@/components/admin/ImageField';
import OrganizationCard from '@/components/admin/OrganizationCard';
import PublishingCard from '@/components/admin/PublishingCard';
import FormField, { Field } from '@/components/form-field';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Spinner } from '@/components/ui/spinner';
import { Textarea } from '@/components/ui/textarea';
import { tr, useT } from '@/i18n';
import { slugify } from '@/lib/slug';
import type { AdminPost, Category, Tag } from '@/types';

const RichTextEditor = lazy(() => import('./RichTextEditor'));

type Props = { post?: AdminPost; categories: Category[]; tags: Tag[] };

export default function PostForm({ post, categories, tags }: Props) {
    const t = useT();
    const { locale } = usePage().props;
    const [imageFieldKey, setImageFieldKey] = useState(0);
    const [slugEdited, setSlugEdited] = useState(post !== undefined);

    // `_method` must be the first key so it precedes the file part in the multipart body (routing.md, "Form method spoofing").
    const form = useForm({
        ...(post ? { _method: 'put' as const } : {}),
        title: post?.title ?? '',
        slug: post?.slug ?? '',
        excerpt: post?.excerpt ?? '',
        language: post?.language ?? locale,
        category_id: post?.category_id ?? ('' as number | ''),
        tag_ids: post?.tags?.map((tag) => tag.id) ?? ([] as number[]),
        body_html: post?.body_html ?? '',
        featured_image: null as File | null,
        remove_featured_image: false,
    });

    const error = (message?: string) => (message ? tr(message, locale) : undefined);
    const tagError = Object.entries(form.errors as Record<string, string | undefined>).find(([key]) =>
        key.startsWith('tag_ids'),
    )?.[1];

    function changeTitle(title: string) {
        form.setData((data) => ({ ...data, title, slug: slugEdited ? data.slug : slugify(title) }));
    }

    function changeSlug(slug: string) {
        setSlugEdited(slug !== '');
        form.setData('slug', slug);
    }

    function toggleTag(id: number, checked: boolean) {
        form.setData((data) => ({
            ...data,
            tag_ids: checked ? [...data.tag_ids, id] : data.tag_ids.filter((tagId) => tagId !== id),
        }));
    }

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        // A null file would be sent as an empty text part, so omit the key instead.
        form.transform(({ featured_image, ...rest }) => (featured_image ? { ...rest, featured_image } : rest));
        form.post(post ? `/admin/posts/${post.id}` : '/admin/posts', {
            forceFormData: true,
            preserveScroll: true,
            // Post visits preserve component state, so clear the file selection once it has been saved.
            onSuccess: () => {
                form.setData((data) => ({ ...data, featured_image: null, remove_featured_image: false }));
                setImageFieldKey((key) => key + 1);
            },
        });
    }

    const editorPlaceholder = (
        <div className="flex min-h-74 items-center justify-center rounded-lg border border-input text-sm text-muted-foreground">
            {t('admin.posts.editor_loading')}
        </div>
    );

    return (
        <form onSubmit={submit} className="flex flex-col gap-6">
            <div className="grid items-start gap-6 lg:grid-cols-[minmax(0,1fr)_20rem]">
                <Card className="min-w-0">
                    <CardHeader>
                        <CardTitle>
                            <h2>{t('admin.posts.section.content')}</h2>
                        </CardTitle>
                    </CardHeader>
                    <CardContent className="flex flex-col gap-6">
                        <FormField
                            id="title"
                            label={t('admin.posts.field.title')}
                            error={form.errors.title}
                            required
                            maxLength={255}
                            value={form.data.title}
                            onChange={(event) => changeTitle(event.target.value)}
                        />
                        <FormField
                            id="slug"
                            label={t('admin.posts.field.slug')}
                            hint={t('admin.posts.field.slug_hint')}
                            error={form.errors.slug}
                            required
                            maxLength={255}
                            value={form.data.slug}
                            onChange={(event) => changeSlug(event.target.value)}
                        />
                        <Field
                            id="excerpt"
                            label={t('admin.posts.field.excerpt')}
                            hint={t('admin.posts.field.excerpt_hint')}
                            error={form.errors.excerpt}
                        >
                            {(control) => (
                                <Textarea
                                    name="excerpt"
                                    rows={3}
                                    maxLength={300}
                                    value={form.data.excerpt}
                                    onChange={(event) => form.setData('excerpt', event.target.value)}
                                    {...control}
                                />
                            )}
                        </Field>
                        <Field id="body_html" label={t('admin.posts.field.body')} error={form.errors.body_html}>
                            {(control) => (
                                <Suspense fallback={editorPlaceholder}>
                                    <RichTextEditor
                                        value={form.data.body_html}
                                        onChange={(html) => form.setData('body_html', html)}
                                        labelledBy={`${control.id}-label`}
                                    />
                                </Suspense>
                            )}
                        </Field>
                    </CardContent>
                </Card>

                <div className="flex min-w-0 flex-col gap-6">
                    <PublishingCard post={post} locale={locale} />

                    <OrganizationCard
                        categories={categories}
                        tags={tags}
                        language={form.data.language}
                        categoryId={form.data.category_id}
                        selected={form.data.tag_ids}
                        errors={{
                            language: error(form.errors.language),
                            category_id: error(form.errors.category_id),
                            tags: error(tagError),
                        }}
                        onLanguage={(language) => form.setData('language', language)}
                        onCategory={(id) => form.setData('category_id', id)}
                        onToggleTag={toggleTag}
                    />

                    <Card>
                        <CardContent>
                            <ImageField
                                key={imageFieldKey}
                                file={form.data.featured_image}
                                onFileChange={(file) =>
                                    form.setData((data) => ({
                                        ...data,
                                        featured_image: file,
                                        remove_featured_image: file ? false : data.remove_featured_image,
                                    }))
                                }
                                currentUrl={post?.featured_image_url ?? null}
                                remove={form.data.remove_featured_image}
                                onRemoveChange={(remove) => form.setData('remove_featured_image', remove)}
                                error={error(form.errors.featured_image)}
                                removeError={error(form.errors.remove_featured_image)}
                            />
                        </CardContent>
                    </Card>
                </div>
            </div>

            <Card className="sticky bottom-4 z-10 flex-row flex-wrap items-center justify-end gap-2 bg-background/90 p-3 shadow-sm backdrop-blur">
                <Button variant="outline" asChild>
                    <Link href="/admin/posts" prefetch>
                        <XIcon aria-hidden="true" />
                        {t('admin.actions.cancel')}
                    </Link>
                </Button>
                <Button type="submit" disabled={form.processing}>
                    {form.processing ? <Spinner /> : <SaveIcon aria-hidden="true" />}
                    {form.processing ? t('admin.actions.saving') : t('admin.actions.save')}
                </Button>
            </Card>
        </form>
    );
}
