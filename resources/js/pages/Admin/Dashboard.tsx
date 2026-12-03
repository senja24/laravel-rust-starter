import { Link, usePage } from '@inertiajs/react';
import {
    ArrowRightIcon,
    CircleCheckIcon,
    FileTextIcon,
    FolderIcon,
    PencilLineIcon,
    PlusIcon,
    TagIcon,
    UsersIcon,
    type LucideIcon,
} from 'lucide-react';

import PageHeader from '@/components/admin/PageHeader';
import StatusBadge from '@/components/admin/StatusBadge';
import { Button } from '@/components/ui/button';
import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { useT, type TKey } from '@/i18n';
import { adminLayout } from '@/layouts/admin-layout';
import { formatDate } from '@/lib/format';
import type { AdminDashboardProps } from '@/types';

type Stat = { label: TKey; hint: TKey; value: number; icon: LucideIcon; href: string };

function StatCard({ stat }: { stat: Stat }) {
    const t = useT();
    const Icon = stat.icon;

    return (
        <Link
            href={stat.href}
            prefetch
            className="group/stat rounded-xl outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50"
        >
            <Card className="h-full transition-colors group-hover/stat:bg-muted/40">
                <CardHeader>
                    <CardDescription>{t(stat.label)}</CardDescription>
                    <CardTitle className="text-3xl font-semibold tabular-nums">{stat.value}</CardTitle>
                    <CardAction>
                        <span className="flex size-9 items-center justify-center rounded-lg bg-muted text-muted-foreground">
                            <Icon className="size-4" aria-hidden="true" />
                        </span>
                    </CardAction>
                </CardHeader>
                <CardContent className="text-muted-foreground">{t(stat.hint)}</CardContent>
            </Card>
        </Link>
    );
}

export default function AdminDashboard({ stats, recent_posts }: AdminDashboardProps) {
    const t = useT();
    const { locale, auth } = usePage().props;
    const user = auth.user;
    const own = user?.role === 'writer';

    const cards: Stat[] = [
        {
            label: own ? 'admin.dashboard.stat.posts_own' : 'admin.dashboard.stat.posts',
            hint: 'admin.dashboard.stat.posts_hint',
            value: stats.posts,
            icon: FileTextIcon,
            href: '/admin/posts',
        },
        {
            label: 'admin.dashboard.stat.published',
            hint: 'admin.dashboard.stat.published_hint',
            value: stats.published,
            icon: CircleCheckIcon,
            href: '/admin/posts?status=published',
        },
        {
            label: 'admin.dashboard.stat.drafts',
            hint: 'admin.dashboard.stat.drafts_hint',
            value: stats.drafts,
            icon: PencilLineIcon,
            href: '/admin/posts?status=draft',
        },
    ];

    if (stats.categories !== undefined) {
        cards.push({
            label: 'admin.dashboard.stat.categories',
            hint: 'admin.dashboard.stat.categories_hint',
            value: stats.categories,
            icon: FolderIcon,
            href: '/admin/categories',
        });
    }
    if (stats.tags !== undefined) {
        cards.push({
            label: 'admin.dashboard.stat.tags',
            hint: 'admin.dashboard.stat.tags_hint',
            value: stats.tags,
            icon: TagIcon,
            href: '/admin/tags',
        });
    }
    if (stats.users !== undefined) {
        cards.push({
            label: 'admin.dashboard.stat.users',
            hint: 'admin.dashboard.stat.users_hint',
            value: stats.users,
            icon: UsersIcon,
            href: '/admin/users',
        });
    }

    const actions: { href: string; label: string; icon: LucideIcon; show: boolean }[] = [
        {
            href: '/admin/posts/create',
            label: t('admin.posts.new'),
            icon: PlusIcon,
            show: user?.can.write_posts === true,
        },
        {
            href: '/admin/categories',
            label: t('admin.dashboard.quick.categories'),
            icon: FolderIcon,
            show: stats.categories !== undefined && user?.can.manage_taxonomy === true,
        },
        {
            href: '/admin/tags',
            label: t('admin.dashboard.quick.tags'),
            icon: TagIcon,
            show: stats.tags !== undefined && user?.can.manage_taxonomy === true,
        },
        {
            href: '/admin/users',
            label: t('admin.dashboard.quick.users'),
            icon: UsersIcon,
            show: stats.users !== undefined && user?.can.manage_users === true,
        },
    ];

    return (
        <>
            <PageHeader
                title={t('admin.dashboard.title')}
                description={t('admin.dashboard.welcome').replace('{name}', () => user?.name ?? '')}
            />
            <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
                {cards.map((stat) => (
                    <StatCard key={stat.label} stat={stat} />
                ))}
            </div>
            <div className="grid gap-4 lg:grid-cols-3">
                <Card className="lg:col-span-2">
                    <CardHeader>
                        <CardTitle>
                            <h2>{t('admin.dashboard.recent.title')}</h2>
                        </CardTitle>
                        <CardDescription>{t('admin.dashboard.recent.description')}</CardDescription>
                        <CardAction>
                            <Button asChild variant="ghost" size="sm">
                                <Link href="/admin/posts" prefetch>
                                    {t('admin.dashboard.recent.view_all')}
                                    <ArrowRightIcon aria-hidden="true" />
                                </Link>
                            </Button>
                        </CardAction>
                    </CardHeader>
                    <CardContent>
                        {recent_posts.length === 0 ? (
                            <p className="py-8 text-center text-muted-foreground">
                                {t('admin.dashboard.recent.empty')}
                            </p>
                        ) : (
                            <ul className="divide-y">
                                {recent_posts.map((post) => (
                                    <li key={post.id} className="flex items-center justify-between gap-4 py-3">
                                        <div className="flex min-w-0 flex-col gap-0.5">
                                            {post.can.update ? (
                                                <Link
                                                    href={`/admin/posts/${post.id}/edit`}
                                                    prefetch
                                                    className="truncate rounded-sm font-medium hover:underline focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none"
                                                >
                                                    {post.title}
                                                </Link>
                                            ) : (
                                                <span className="truncate font-medium">{post.title}</span>
                                            )}
                                            <span className="truncate text-muted-foreground">
                                                {[post.category?.name, formatDate(post.updated_at, locale)]
                                                    .filter(Boolean)
                                                    .join(' · ')}
                                            </span>
                                        </div>
                                        <StatusBadge status={post.status} />
                                    </li>
                                ))}
                            </ul>
                        )}
                    </CardContent>
                </Card>
                <Card>
                    <CardHeader>
                        <CardTitle>
                            <h2>{t('admin.dashboard.quick.title')}</h2>
                        </CardTitle>
                        <CardDescription>{t('admin.dashboard.quick.description')}</CardDescription>
                    </CardHeader>
                    <CardContent className="flex flex-col gap-2">
                        {actions
                            .filter((action) => action.show)
                            .map((action) => (
                                <Button key={action.href} asChild variant="outline" className="h-9 justify-start">
                                    <Link href={action.href} prefetch>
                                        <action.icon aria-hidden="true" />
                                        {action.label}
                                    </Link>
                                </Button>
                            ))}
                    </CardContent>
                </Card>
            </div>
        </>
    );
}

AdminDashboard.layout = adminLayout({ title: 'admin.dashboard.title' });
