import { Link, usePage } from '@inertiajs/react';
import { ExternalLink, FileText, Folder, LayoutDashboard, Newspaper, Tag, Users, type LucideIcon } from 'lucide-react';
import { useEffect } from 'react';

import AppLogo from '@/components/app-logo';
import { NavFooter } from '@/components/nav-footer';
import { NavMain } from '@/components/nav-main';
import { NavUser } from '@/components/nav-user';
import {
    Sidebar,
    SidebarContent,
    SidebarFooter,
    SidebarHeader,
    SidebarMenu,
    SidebarMenuButton,
    SidebarMenuItem,
    useSidebar,
} from '@/components/ui/sidebar';
import { useCurrentUrl } from '@/hooks/use-current-url';
import { useT, type TKey } from '@/i18n';
import type { Can, NavItem } from '@/types';

type NavEntry = { href: string; label: TKey; permission: keyof Can; icon: LucideIcon; exact?: boolean };

const dashboardItems: NavEntry[] = [
    { href: '/admin', label: 'admin.nav.dashboard', permission: 'access_admin', icon: LayoutDashboard, exact: true },
];

const blogItems: NavEntry[] = [
    { href: '/admin/posts', label: 'admin.nav.posts', permission: 'write_posts', icon: FileText },
    { href: '/admin/categories', label: 'admin.nav.categories', permission: 'manage_taxonomy', icon: Folder },
    { href: '/admin/tags', label: 'admin.nav.tags', permission: 'manage_taxonomy', icon: Tag },
];

const managementItems: NavEntry[] = [
    { href: '/admin/users', label: 'admin.nav.users', permission: 'manage_users', icon: Users },
];

export function AppSidebar() {
    const t = useT();
    const user = usePage().props.auth.user;
    const { currentUrl } = useCurrentUrl();
    const { setOpenMobile } = useSidebar();

    useEffect(() => {
        setOpenMobile(false);
    }, [currentUrl, setOpenMobile]);

    const visible = (entries: NavEntry[]): NavItem[] =>
        entries
            .filter((item) => user?.can[item.permission] === true)
            .map((item) => ({
                title: t(item.label),
                href: item.href,
                icon: item.icon,
                ...(item.exact ? { exact: true } : {}),
            }));
    const blogNav = visible(blogItems);
    const contentNav: NavItem[] = [
        ...visible(dashboardItems),
        ...(blogNav.length > 1
            ? [{ title: t('admin.nav.blog'), href: blogNav[0]!.href, icon: Newspaper, children: blogNav }]
            : blogNav),
    ];
    const managementNav = visible(managementItems);

    const footerNavItems: NavItem[] = [{ title: t('admin.nav.view_site'), href: '/', icon: ExternalLink }];

    return (
        <Sidebar collapsible="icon" variant="inset">
            <SidebarHeader>
                <SidebarMenu>
                    <SidebarMenuItem>
                        <SidebarMenuButton size="lg" asChild>
                            <Link href="/admin" prefetch>
                                <AppLogo />
                            </Link>
                        </SidebarMenuButton>
                    </SidebarMenuItem>
                </SidebarMenu>
            </SidebarHeader>

            <SidebarContent>
                <nav aria-label={t('admin.nav.label')}>
                    <NavMain items={contentNav} label={t('admin.nav.content')} />
                    {managementNav.length > 0 && <NavMain items={managementNav} label={t('admin.nav.management')} />}
                </nav>
            </SidebarContent>

            <SidebarFooter>
                <NavFooter items={footerNavItems} className="mt-auto" />
                <NavUser />
            </SidebarFooter>
        </Sidebar>
    );
}
