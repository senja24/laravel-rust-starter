import { Head, usePage } from '@inertiajs/react';
import { Palette, ShieldCheck, UserRound } from 'lucide-react';
import type { ReactNode } from 'react';

import AppLayout from '@/layouts/app-layout';
import PublicLayout from '@/layouts/public-layout';
import SettingsLayout from '@/layouts/settings/layout';
import { useT } from '@/i18n';
import type { NavItem } from '@/types';

/**
 * Staff get the admin sidebar shell; members (no admin access) get the public site shell, so admin navigation is
 * never rendered for them. Both wrap the same settings layout and nav.
 */
export default function SettingsShell({ title, children }: { title: string; children: ReactNode }) {
    const t = useT();
    const currentPath = usePage().url.split('?')[0] ?? '/settings/profile';
    const canAccessAdmin = usePage().props.auth.user?.can.access_admin === true;

    const items: NavItem[] = [
        { title: t('settings.nav.profile'), href: '/settings/profile', icon: UserRound },
        { title: t('settings.nav.security'), href: '/settings/security', icon: ShieldCheck },
        { title: t('settings.nav.appearance'), href: '/settings/appearance', icon: Palette },
    ];

    const content = (
        <SettingsLayout title={t('settings.title')} description={t('settings.description')} items={items}>
            {children}
        </SettingsLayout>
    );

    if (canAccessAdmin) {
        return (
            <AppLayout title={title} flush breadcrumbs={[{ title, href: currentPath }]}>
                {content}
            </AppLayout>
        );
    }

    return (
        <PublicLayout>
            <Head title={title} />
            <div className="mx-auto w-full max-w-5xl px-2 lg:px-4">{content}</div>
        </PublicLayout>
    );
}
