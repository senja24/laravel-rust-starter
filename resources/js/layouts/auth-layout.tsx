import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

import '@/i18n/namespaces/auth';
import LazyToaster from '@/components/lazy-toaster';
import { useFlashToast } from '@/hooks/use-flash-toast';
import { useDocumentLang, useT, type TKey } from '@/i18n';
import AuthLayoutTemplate from '@/layouts/auth/auth-simple-layout';
import type { PageLayout } from '@/layouts/page-layout';

export default function AuthLayout({
    title,
    description,
    children,
}: {
    title: TKey;
    description?: TKey;
    children: ReactNode;
}) {
    const t = useT();

    useDocumentLang();
    useFlashToast();

    return (
        <AuthLayoutTemplate title={t(title)} description={description === undefined ? '' : t(description)}>
            <Head title={t(title)} />
            {children}
            <LazyToaster />
        </AuthLayoutTemplate>
    );
}

/** The `layout` for an auth page; the heading and description are keys so the layout can stay mounted between pages. */
export function authLayout(title: TKey, description?: TKey): PageLayout {
    return [AuthLayout, { title, description }];
}
