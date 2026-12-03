import { usePage } from '@inertiajs/react';
import { FileTextIcon, PencilIcon, PlusIcon, Trash2Icon, type LucideIcon } from 'lucide-react';
import { useRef, useState, type Ref } from 'react';

import { DataCard, DataFooter, DataTable, DataToolbar } from '@/components/admin/DataTable';
import DeleteDialog, { type DeleteTarget } from '@/components/admin/DeleteDialog';
import EmptyState from '@/components/admin/EmptyState';
import FilteredEmpty, { ClearFiltersButton } from '@/components/admin/FilteredEmpty';
import PageHeader from '@/components/admin/PageHeader';
import RowActions from '@/components/admin/RowActions';
import SearchInput from '@/components/admin/SearchInput';
import TaxonomyFormDialog from '@/components/admin/TaxonomyFormDialog';
import { useTableFilters } from '@/components/admin/use-table-filters';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { DropdownMenuItem, DropdownMenuSeparator } from '@/components/ui/dropdown-menu';
import { TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { useT, type TKey } from '@/i18n';
import AdminLayout from '@/layouts/admin-layout';
import { formatDate } from '@/lib/format';
import { pageHeading } from '@/lib/focus';
import type { Category, Paginator, TaxonomyFilters } from '@/types';

export type TaxonomyCopy = {
    title: TKey;
    description: TKey;
    nav: TKey;
    add: TKey;
    addDescription: TKey;
    edit: TKey;
    editDescription: TKey;
    searchLabel: TKey;
    searchPlaceholder: TKey;
    emptyTitle: TKey;
    emptyDescription: TKey;
};

type Props = {
    baseUrl: string;
    items: Paginator<Category>;
    filters: TaxonomyFilters;
    copy: TaxonomyCopy;
    emptyIcon: LucideIcon;
};

export default function TaxonomyIndex({ baseUrl, items, filters, copy, emptyIcon }: Props) {
    const t = useT();
    const { locale } = usePage().props;
    const table = useTableFilters(baseUrl, filters);
    const [open, setOpen] = useState(false);
    // Kept after closing so the dialog does not flip to create mode while it animates out.
    const [editing, setEditing] = useState<Category | null>(null);
    const [deleting, setDeleting] = useState<DeleteTarget | null>(null);
    const showCount = items.data.some((item) => item.posts_count !== undefined);
    const breadcrumbs = [{ title: t(copy.nav), href: baseUrl }];

    const returnFocus = useRef<() => HTMLElement | null>(() => null);
    const headerAddButton = useRef<HTMLButtonElement>(null);

    function openForm(item: Category | null, restoreFocus: () => HTMLElement | null) {
        returnFocus.current = restoreFocus;
        setEditing(item);
        setOpen(true);
    }

    const renderAddButton = (ref?: Ref<HTMLButtonElement>) => (
        <Button
            ref={ref}
            type="button"
            onClick={(event) => {
                const trigger = event.currentTarget;

                openForm(null, () => trigger);
            }}
        >
            <PlusIcon aria-hidden="true" />
            {t(copy.add)}
        </Button>
    );

    return (
        <AdminLayout title={t(copy.title)} breadcrumbs={breadcrumbs}>
            <PageHeader
                title={t(copy.title)}
                description={t(copy.description)}
                actions={renderAddButton(headerAddButton)}
            />
            <DataCard>
                <DataToolbar>
                    <SearchInput
                        label={t(copy.searchLabel)}
                        placeholder={t(copy.searchPlaceholder)}
                        value={table.search}
                        onChange={(event) => table.setSearch(event.target.value)}
                    />
                    {table.active && <ClearFiltersButton onClear={table.clear} />}
                </DataToolbar>
                {items.data.length === 0 ? (
                    table.active ? (
                        <FilteredEmpty onClear={table.clear} />
                    ) : (
                        <EmptyState icon={emptyIcon} title={t(copy.emptyTitle)} description={t(copy.emptyDescription)}>
                            {renderAddButton()}
                        </EmptyState>
                    )
                ) : (
                    <DataTable>
                        <TableHeader>
                            <TableRow className="hover:bg-transparent">
                                <TableHead>{t('admin.taxonomy.field.name')}</TableHead>
                                <TableHead className="hidden sm:table-cell">{t('admin.taxonomy.field.slug')}</TableHead>
                                {showCount && <TableHead>{t('admin.taxonomy.col.posts_count')}</TableHead>}
                                <TableHead className="hidden md:table-cell">
                                    {t('admin.taxonomy.col.created')}
                                </TableHead>
                                <TableHead className="w-12 text-right">
                                    <span className="sr-only">{t('admin.table.actions')}</span>
                                </TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {items.data.map((item) => (
                                <TableRow key={item.id} data-row={item.id}>
                                    <TableCell className="font-medium">{item.name}</TableCell>
                                    <TableCell className="hidden text-muted-foreground sm:table-cell">
                                        {item.slug}
                                    </TableCell>
                                    {showCount && (
                                        <TableCell>
                                            <Badge variant="secondary" icon={FileTextIcon} className="tabular-nums">
                                                {item.posts_count ?? 0}
                                            </Badge>
                                        </TableCell>
                                    )}
                                    <TableCell className="hidden whitespace-nowrap text-muted-foreground md:table-cell">
                                        {formatDate(item.created_at, locale)}
                                    </TableCell>
                                    <TableCell className="text-right">
                                        <RowActions name={item.name}>
                                            <DropdownMenuItem
                                                onSelect={() =>
                                                    openForm(item, () =>
                                                        document.querySelector<HTMLElement>(
                                                            `[data-row="${item.id}"] [aria-haspopup="menu"]`,
                                                        ),
                                                    )
                                                }
                                            >
                                                <PencilIcon aria-hidden="true" />
                                                {t('admin.actions.edit')}
                                            </DropdownMenuItem>
                                            <DropdownMenuSeparator />
                                            <DropdownMenuItem
                                                variant="destructive"
                                                onSelect={() =>
                                                    setDeleting({ url: `${baseUrl}/${item.id}`, name: item.name })
                                                }
                                            >
                                                <Trash2Icon aria-hidden="true" />
                                                {t('admin.actions.delete')}
                                            </DropdownMenuItem>
                                        </RowActions>
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </DataTable>
                )}
                <DataFooter page={items} />
            </DataCard>
            <DeleteDialog target={deleting} onClose={() => setDeleting(null)} />
            <TaxonomyFormDialog
                open={open}
                onOpenChange={setOpen}
                baseUrl={baseUrl}
                item={editing}
                returnFocus={() => returnFocus.current()}
                fallbackFocus={() => {
                    if (headerAddButton.current?.isConnected) {
                        return headerAddButton.current;
                    }

                    return pageHeading();
                }}
                title={t(editing ? copy.edit : copy.add)}
                description={t(editing ? copy.editDescription : copy.addDescription)}
            />
        </AdminLayout>
    );
}
