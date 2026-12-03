import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { Toaster } from '@/components/ui/sonner';
import { useFlashToast } from '@/hooks/use-flash-toast';
import { useDocumentLang } from '@/i18n';
import AppLayoutTemplate from '@/layouts/app/app-sidebar-layout';
import type { BreadcrumbItem } from '@/types';

export default function AppLayout({
    title,
    breadcrumbs = [],
    flush = false,
    children,
}: {
    title: string;
    breadcrumbs?: BreadcrumbItem[];
    flush?: boolean;
    children: ReactNode;
}) {
    useDocumentLang();
    useFlashToast();

    return (
        <AppLayoutTemplate breadcrumbs={breadcrumbs}>
            <Head title={title} />
            <div
                className={flush ? 'flex h-full flex-1 flex-col' : 'flex h-full flex-1 flex-col rounded-xl p-4 md:p-6'}
            >
                {children}
            </div>
            <Toaster />
        </AppLayoutTemplate>
    );
}
