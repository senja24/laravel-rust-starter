import type { ReactNode } from 'react';

import '@/i18n/namespaces/admin';
import LazyToaster from '@/components/lazy-toaster';
import { useFlashToast } from '@/hooks/use-flash-toast';
import { useDocumentLang, useT } from '@/i18n';
import AppLayoutTemplate from '@/layouts/app/app-sidebar-layout';
import type { LayoutBreadcrumb } from '@/layouts/page-layout';

/** The admin sidebar shell. It stays mounted across visits, so the sidebar keeps its state and scroll position. */
export default function AppLayout({
    breadcrumbs = [],
    children,
}: {
    breadcrumbs?: LayoutBreadcrumb[];
    children: ReactNode;
}) {
    const t = useT();

    // Every page in the shell, admin or settings, hangs off the dashboard.
    const trail: LayoutBreadcrumb[] = [{ title: 'admin.nav.dashboard', href: '/admin' }, ...breadcrumbs];

    useDocumentLang();
    useFlashToast();

    return (
        <AppLayoutTemplate breadcrumbs={trail.map((item) => ({ title: t(item.title), href: item.href }))}>
            {children}
            <LazyToaster />
        </AppLayoutTemplate>
    );
}
