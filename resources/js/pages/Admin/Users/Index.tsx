import { Link, usePage } from '@inertiajs/react';
import { PencilIcon, ShieldOffIcon, Trash2Icon, UserCheckIcon, UsersIcon } from 'lucide-react';
import { useState } from 'react';

import { DataCard, DataFooter, DataTable, DataToolbar } from '@/components/admin/DataTable';
import DeleteDialog, { type DeleteTarget } from '@/components/admin/DeleteDialog';
import EmptyState from '@/components/admin/EmptyState';
import FilteredEmpty, { ClearFiltersButton } from '@/components/admin/FilteredEmpty';
import PageHeader from '@/components/admin/PageHeader';
import ResetTwoFactorDialog, { type ResetTwoFactorTarget } from '@/components/admin/ResetTwoFactorDialog';
import TwoFactorBadges from '@/components/admin/TwoFactorBadges';
import RowActions from '@/components/admin/RowActions';
import SearchInput from '@/components/admin/SearchInput';
import { useTableFilters } from '@/components/admin/use-table-filters';
import RoleBadge from '@/components/role-badge';
import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import { Badge } from '@/components/ui/badge';
import { DropdownMenuItem, DropdownMenuSeparator } from '@/components/ui/dropdown-menu';
import { TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { useInitials } from '@/hooks/use-initials';
import { useT } from '@/i18n';
import { adminLayout } from '@/layouts/admin-layout';
import { formatDate } from '@/lib/format';
import type { AdminUsersIndexProps } from '@/types';

export default function AdminUsersIndex({ users, filters, actor_two_factor: actorTwoFactor }: AdminUsersIndexProps) {
    const t = useT();
    const getInitials = useInitials();
    const { locale, auth } = usePage().props;
    const currentUserId = auth.user?.id;
    const table = useTableFilters('/admin/users', filters, ['users', 'filters']);
    const [deleting, setDeleting] = useState<DeleteTarget | null>(null);
    const [resetting, setResetting] = useState<ResetTwoFactorTarget | null>(null);

    return (
        <>
            <PageHeader title={t('admin.users.title')} description={t('admin.users.description')} />
            <DataCard>
                <DataToolbar>
                    <SearchInput
                        label={t('admin.users.search_label')}
                        placeholder={t('admin.users.search_placeholder')}
                        value={table.search}
                        onChange={(event) => table.setSearch(event.target.value)}
                    />
                    {table.active && <ClearFiltersButton onClear={table.clear} />}
                </DataToolbar>
                {users.data.length === 0 ? (
                    table.active ? (
                        <FilteredEmpty onClear={table.clear} />
                    ) : (
                        <EmptyState
                            icon={UsersIcon}
                            title={t('admin.users.empty_title')}
                            description={t('admin.users.empty_description')}
                        />
                    )
                ) : (
                    <DataTable>
                        <TableHeader>
                            <TableRow className="hover:bg-transparent">
                                <TableHead>{t('admin.users.col.name')}</TableHead>
                                <TableHead>{t('admin.users.col.role')}</TableHead>
                                <TableHead className="hidden sm:table-cell">{t('admin.users.col.posts')}</TableHead>
                                <TableHead className="hidden md:table-cell">{t('admin.users.col.joined')}</TableHead>
                                <TableHead className="w-12 text-right">
                                    <span className="sr-only">{t('admin.table.actions')}</span>
                                </TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {users.data.map((user) => {
                                const isSelf = user.id === currentUserId;
                                const canResetTwoFactor =
                                    actorTwoFactor &&
                                    !isSelf &&
                                    !user.email_restore_pending &&
                                    (user.two_factor_enabled || user.passkeys_count > 0);

                                return (
                                    <TableRow key={user.id}>
                                        <TableCell>
                                            <div className="flex items-center gap-3">
                                                <Avatar>
                                                    <AvatarFallback className="text-xs">
                                                        {getInitials(user.name)}
                                                    </AvatarFallback>
                                                </Avatar>
                                                <div className="flex min-w-0 flex-col gap-0.5">
                                                    <span className="flex items-center gap-2 font-medium">
                                                        <span className="truncate">{user.name}</span>
                                                        {isSelf && (
                                                            <Badge variant="outline" icon={UserCheckIcon}>
                                                                {t('admin.users.you')}
                                                            </Badge>
                                                        )}
                                                    </span>
                                                    <span className="truncate text-muted-foreground">{user.email}</span>
                                                    <TwoFactorBadges user={user} />
                                                </div>
                                            </div>
                                        </TableCell>
                                        <TableCell>
                                            <RoleBadge
                                                role={user.role}
                                                variant={user.role === 'admin' ? 'default' : 'secondary'}
                                            />
                                        </TableCell>
                                        <TableCell className="hidden tabular-nums sm:table-cell">
                                            {user.posts_count}
                                        </TableCell>
                                        <TableCell className="hidden whitespace-nowrap text-muted-foreground md:table-cell">
                                            {formatDate(user.created_at, locale)}
                                        </TableCell>
                                        <TableCell className="text-right">
                                            <RowActions name={user.name}>
                                                {isSelf ? (
                                                    <DropdownMenuItem disabled>
                                                        <PencilIcon aria-hidden="true" />
                                                        {t('admin.actions.edit')}
                                                    </DropdownMenuItem>
                                                ) : (
                                                    <DropdownMenuItem asChild>
                                                        <Link href={`/admin/users/${user.id}/edit`} prefetch>
                                                            <PencilIcon aria-hidden="true" />
                                                            {t('admin.actions.edit')}
                                                        </Link>
                                                    </DropdownMenuItem>
                                                )}
                                                <DropdownMenuSeparator />
                                                <DropdownMenuItem
                                                    variant="destructive"
                                                    disabled={!canResetTwoFactor}
                                                    onSelect={() =>
                                                        setResetting({
                                                            id: user.id,
                                                            name: user.name,
                                                            email: user.email,
                                                        })
                                                    }
                                                >
                                                    <ShieldOffIcon aria-hidden="true" />
                                                    {t('admin.users.reset_two_factor')}
                                                </DropdownMenuItem>
                                                <DropdownMenuItem
                                                    variant="destructive"
                                                    disabled={isSelf || (user.role === 'admin' && !actorTwoFactor)}
                                                    onSelect={() =>
                                                        setDeleting({
                                                            url: `/admin/users/${user.id}`,
                                                            name: user.name,
                                                            secondFactor: user.role === 'admin',
                                                        })
                                                    }
                                                >
                                                    <Trash2Icon aria-hidden="true" />
                                                    {t('admin.actions.delete')}
                                                </DropdownMenuItem>
                                            </RowActions>
                                        </TableCell>
                                    </TableRow>
                                );
                            })}
                        </TableBody>
                    </DataTable>
                )}
                <DataFooter page={users} only={['users', 'filters']} />
            </DataCard>
            <DeleteDialog target={deleting} onClose={() => setDeleting(null)} />
            <ResetTwoFactorDialog target={resetting} onClose={() => setResetting(null)} />
        </>
    );
}

AdminUsersIndex.layout = adminLayout({
    title: 'admin.users.title',
    breadcrumbs: [{ title: 'admin.nav.users', href: '/admin/users' }],
});
