import type { ReactNode } from 'react';

import { useT } from '@/i18n';
import AppLayout from '@/layouts/app-layout';
import { cn } from '@/lib/utils';
import type { BreadcrumbItem } from '@/types';

export default function AdminLayout({
    title,
    breadcrumbs = [],
    width = 'default',
    children,
}: {
    title: string;
    breadcrumbs?: BreadcrumbItem[];
    width?: 'default' | 'narrow';
    children: ReactNode;
}) {
    const t = useT();
    const trail = [{ title: t('admin.nav.dashboard'), href: '/admin' }, ...breadcrumbs];

    return (
        <AppLayout title={title} breadcrumbs={trail}>
            <div
                className={cn(
                    'mx-auto flex w-full flex-1 flex-col gap-6',
                    width === 'narrow' ? 'max-w-2xl' : 'max-w-7xl',
                )}
            >
                {children}
            </div>
        </AppLayout>
    );
}
