import { Link, router, usePage } from '@inertiajs/react';
import { FileTextIcon, PencilIcon, PlusIcon, Trash2Icon, UndoIcon, UploadIcon } from 'lucide-react';
import { useState } from 'react';

import { DataCard, DataFooter, DataTable, DataToolbar } from '@/components/admin/DataTable';
import DeleteDialog, { type DeleteTarget } from '@/components/admin/DeleteDialog';
import EmptyState from '@/components/admin/EmptyState';
import FilteredEmpty, { ClearFiltersButton } from '@/components/admin/FilteredEmpty';
import PageHeader from '@/components/admin/PageHeader';
import RowActions from '@/components/admin/RowActions';
import SearchInput from '@/components/admin/SearchInput';
import StatusBadge from '@/components/admin/StatusBadge';
import { useTableFilters } from '@/components/admin/use-table-filters';
import FilterSelect from '@/components/filter-select';
import LanguageBadge from '@/components/language-badge';
import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import { Button } from '@/components/ui/button';
import { DropdownMenuItem, DropdownMenuSeparator } from '@/components/ui/dropdown-menu';
import { TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { useInitials } from '@/hooks/use-initials';
import { useT } from '@/i18n';
import { adminLayout } from '@/layouts/admin-layout';
import { formatDate } from '@/lib/format';
import type { AdminPostsIndexProps } from '@/types';

export default function AdminPostsIndex({ posts, filters }: AdminPostsIndexProps) {
    const t = useT();
    const getInitials = useInitials();
    const { locale, auth } = usePage().props;
    const table = useTableFilters('/admin/posts', filters, ['posts', 'filters']);
    const [deleting, setDeleting] = useState<DeleteTarget | null>(null);
    const canWrite = auth.user?.can.write_posts === true;

    return (
        <>
            <PageHeader
                title={t('admin.posts.title')}
                description={t('admin.posts.description')}
                actions={
                    canWrite && (
                        <Button asChild>
                            <Link href="/admin/posts/create" prefetch>
                                <PlusIcon aria-hidden="true" />
                                {t('admin.posts.new')}
                            </Link>
                        </Button>
                    )
                }
            />
            <DataCard>
                <DataToolbar>
                    <SearchInput
                        label={t('admin.posts.search_label')}
                        placeholder={t('admin.posts.search_placeholder')}
                        value={table.search}
                        onChange={(event) => table.setSearch(event.target.value)}
                    />
                    <FilterSelect
                        label={t('admin.filter.status')}
                        className="h-9 w-full sm:w-44"
                        value={filters.status}
                        onChange={(value) => table.change('status', value ?? 'all')}
                        allLabel={t('admin.filter.status_all')}
                        options={[
                            { value: 'draft', label: t('admin.posts.status.draft') },
                            { value: 'published', label: t('admin.posts.status.published') },
                        ]}
                    />
                    <FilterSelect
                        label={t('admin.filter.language')}
                        className="h-9 w-full sm:w-44"
                        value={filters.language}
                        onChange={(value) => table.change('language', value ?? 'all')}
                        allLabel={t('admin.filter.language_all')}
                        options={[
                            { value: 'id', label: t('admin.language.id') },
                            { value: 'en', label: t('admin.language.en') },
                        ]}
                    />
                    {table.active && <ClearFiltersButton onClear={table.clear} />}
                </DataToolbar>
                {posts.data.length === 0 ? (
                    table.active ? (
                        <FilteredEmpty onClear={table.clear} />
                    ) : (
                        <EmptyState
                            icon={FileTextIcon}
                            title={t('admin.posts.empty_title')}
                            description={t('admin.posts.empty_description')}
                        >
                            {canWrite && (
                                <Button asChild>
                                    <Link href="/admin/posts/create" prefetch>
                                        <PlusIcon aria-hidden="true" />
                                        {t('admin.posts.new')}
                                    </Link>
                                </Button>
                            )}
                        </EmptyState>
                    )
                ) : (
                    <DataTable>
                        <TableHeader>
                            <TableRow className="hover:bg-transparent">
                                <TableHead>{t('admin.posts.col.title')}</TableHead>
                                <TableHead>{t('admin.posts.col.status')}</TableHead>
                                <TableHead className="hidden md:table-cell">{t('admin.posts.col.language')}</TableHead>
                                <TableHead className="hidden lg:table-cell">{t('admin.posts.col.author')}</TableHead>
                                <TableHead className="hidden sm:table-cell">{t('admin.posts.col.updated')}</TableHead>
                                <TableHead className="w-12 text-right">
                                    <span className="sr-only">{t('admin.table.actions')}</span>
                                </TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {posts.data.map((post) => {
                                const subline = [post.category?.name, post.excerpt ?? `/${post.slug}`]
                                    .filter(Boolean)
                                    .join(' · ');

                                return (
                                    <TableRow key={post.id}>
                                        <TableCell className="max-w-40 sm:max-w-xs lg:max-w-md">
                                            <div className="flex flex-col gap-0.5">
                                                <span className="truncate font-medium">{post.title}</span>
                                                <span className="truncate text-muted-foreground">{subline}</span>
                                            </div>
                                        </TableCell>
                                        <TableCell>
                                            <StatusBadge status={post.status} />
                                        </TableCell>
                                        <TableCell className="hidden md:table-cell">
                                            <LanguageBadge language={post.language} />
                                        </TableCell>
                                        <TableCell className="hidden lg:table-cell">
                                            <div className="flex items-center gap-2">
                                                <Avatar size="sm">
                                                    <AvatarFallback className="text-xs">
                                                        {getInitials(post.author_name)}
                                                    </AvatarFallback>
                                                </Avatar>
                                                <span className="truncate">{post.author_name}</span>
                                            </div>
                                        </TableCell>
                                        <TableCell className="hidden whitespace-nowrap text-muted-foreground sm:table-cell">
                                            {formatDate(post.updated_at, locale)}
                                        </TableCell>
                                        <TableCell className="text-right">
                                            {(post.can.update || post.can.publish || post.can.delete) && (
                                                <RowActions name={post.title}>
                                                    {post.can.update && (
                                                        <DropdownMenuItem asChild>
                                                            <Link href={`/admin/posts/${post.id}/edit`} prefetch>
                                                                <PencilIcon aria-hidden="true" />
                                                                {t('admin.actions.edit')}
                                                            </Link>
                                                        </DropdownMenuItem>
                                                    )}
                                                    {post.can.publish && (
                                                        <DropdownMenuItem
                                                            onSelect={() =>
                                                                post.status === 'draft'
                                                                    ? router.post(
                                                                          `/admin/posts/${post.id}/published`,
                                                                          {},
                                                                          { preserveScroll: true },
                                                                      )
                                                                    : router.delete(
                                                                          `/admin/posts/${post.id}/published`,
                                                                          { preserveScroll: true },
                                                                      )
                                                            }
                                                        >
                                                            {post.status === 'draft' ? (
                                                                <UploadIcon aria-hidden="true" />
                                                            ) : (
                                                                <UndoIcon aria-hidden="true" />
                                                            )}
                                                            {post.status === 'draft'
                                                                ? t('admin.actions.publish')
                                                                : t('admin.actions.unpublish')}
                                                        </DropdownMenuItem>
                                                    )}
                                                    {post.can.delete && (
                                                        <>
                                                            <DropdownMenuSeparator />
                                                            <DropdownMenuItem
                                                                variant="destructive"
                                                                onSelect={() =>
                                                                    setDeleting({
                                                                        url: `/admin/posts/${post.id}`,
                                                                        name: post.title,
                                                                    })
                                                                }
                                                            >
                                                                <Trash2Icon aria-hidden="true" />
                                                                {t('admin.actions.delete')}
                                                            </DropdownMenuItem>
                                                        </>
                                                    )}
                                                </RowActions>
                                            )}
                                        </TableCell>
                                    </TableRow>
                                );
                            })}
                        </TableBody>
                    </DataTable>
                )}
                <DataFooter page={posts} only={['posts', 'filters']} />
            </DataCard>
            <DeleteDialog target={deleting} onClose={() => setDeleting(null)} />
        </>
    );
}

AdminPostsIndex.layout = adminLayout({
    title: 'admin.posts.title',
    breadcrumbs: [{ title: 'admin.nav.posts', href: '/admin/posts' }],
});
