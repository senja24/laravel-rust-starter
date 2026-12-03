import { Head, usePage } from '@inertiajs/react';
import { Palette, ShieldCheck, UserRound } from 'lucide-react';
import type { ComponentType, ReactNode } from 'react';

import '@/i18n/namespaces/auth';
import '@/i18n/namespaces/settings';
import { useT, type TKey } from '@/i18n';
import type { LayoutEntry, PageLayout } from '@/layouts/page-layout';
import PublicLayout from '@/layouts/public-layout';
import SettingsLayout from '@/layouts/settings/layout';
import type { NavItem, SharedProps } from '@/types';

/**
 * The settings content frame. Staff sit in the admin sidebar shell and members in the public site shell, so admin
 * navigation is never rendered for members; both wrap the same settings layout and nav.
 */
export default function SettingsShell({ title, children }: { title: TKey; children: ReactNode }) {
    const t = useT();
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

    return (
        <>
            <Head title={t(title)} />
            {canAccessAdmin ? (
                <div className="flex h-full flex-1 flex-col">{content}</div>
            ) : (
                <div className="mx-auto w-full max-w-5xl px-2 lg:px-4">{content}</div>
            )}
        </>
    );
}

const isStaff = (props: Partial<SharedProps>) => props.auth?.user?.can.access_admin === true;

let adminShell: ComponentType<never> | undefined;

/**
 * Loads the admin sidebar shell for staff before the page renders (see `resolve` in `app.tsx`), so members, who
 * never see it, do not download the sidebar, its menus or the admin dictionary.
 */
export async function prepareSettingsLayout(page: { props: unknown }): Promise<void> {
    if (isStaff(page.props as Partial<SharedProps>) && adminShell === undefined) {
        adminShell = (await import('@/layouts/app-layout')).default;
    }
}

/** The `layout` for a settings page: staff share the admin shell (and keep its sidebar mounted), members the public one. */
export function settingsLayout(title: TKey, href: string): PageLayout {
    return (props: SharedProps): LayoutEntry[] => {
        if (isStaff(props) && adminShell === undefined && import.meta.env.DEV) {
            console.warn('Staff are getting the public shell on a settings page: prepareSettingsLayout did not run.');
        }

        return isStaff(props) && adminShell !== undefined
            ? [
                  [adminShell, { breadcrumbs: [{ title, href }] }],
                  [SettingsShell, { title }],
              ]
            : [PublicLayout, [SettingsShell, { title }]];
    };
}
