import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { useT, type TKey } from '@/i18n';
import AppLayout from '@/layouts/app-layout';
import type { LayoutBreadcrumb, PageLayout } from '@/layouts/page-layout';
import { cn } from '@/lib/utils';

/** The content frame inside the sidebar shell; the page title lives here so it follows each page's props. */
export default function AdminLayout({
    title,
    width = 'default',
    children,
}: {
    title: TKey;
    width?: 'default' | 'narrow';
    children: ReactNode;
}) {
    const t = useT();

    return (
        <>
            <Head title={t(title)} />
            <div className="flex h-full flex-1 flex-col rounded-xl p-4 md:p-6">
                <div
                    className={cn(
                        'mx-auto flex w-full flex-1 flex-col gap-6',
                        width === 'narrow' ? 'max-w-2xl' : 'max-w-7xl',
                    )}
                >
                    {children}
                </div>
            </div>
        </>
    );
}

/** The `layout` for an admin page: sidebar shell (persistent, adds the dashboard as the first crumb) plus content frame. */
export function adminLayout({
    title,
    breadcrumbs = [],
    width,
}: {
    title: TKey;
    breadcrumbs?: LayoutBreadcrumb[];
    width?: 'default' | 'narrow';
}): PageLayout {
    return [
        [AppLayout, { breadcrumbs }],
        [AdminLayout, { title, width }],
    ];
}
