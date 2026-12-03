import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { Toaster } from '@/components/ui/sonner';
import { useFlashToast } from '@/hooks/use-flash-toast';
import { useDocumentLang } from '@/i18n';
import AuthLayoutTemplate from '@/layouts/auth/auth-simple-layout';

export default function AuthLayout({
    title = '',
    description = '',
    children,
}: {
    title?: string;
    description?: string;
    children: ReactNode;
}) {
    useDocumentLang();
    useFlashToast();

    return (
        <AuthLayoutTemplate title={title} description={description}>
            <Head title={title} />
            {children}
            <Toaster />
        </AuthLayoutTemplate>
    );
}
