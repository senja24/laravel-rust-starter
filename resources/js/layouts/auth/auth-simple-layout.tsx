import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import AppLogoIcon from '@/components/app-logo-icon';
import AppearanceMenu from '@/components/appearance-menu';
import Heading from '@/components/heading';
import LanguageSwitch from '@/components/LanguageSwitch';
import { useT } from '@/i18n';

export default function AuthSimpleLayout({
    children,
    title,
    description,
}: {
    children: ReactNode;
    title: string;
    description?: string;
}) {
    const t = useT();

    return (
        <div className="flex min-h-svh flex-col items-center justify-center gap-6 bg-background p-6 md:p-10">
            <div className="absolute top-4 right-4 flex items-center gap-2">
                <LanguageSwitch />
                <AppearanceMenu />
            </div>
            <div className="w-full max-w-sm">
                <div className="flex flex-col gap-8">
                    <div className="flex flex-col items-center gap-4">
                        <Link href="/" prefetch className="flex flex-col items-center gap-2 font-medium">
                            <div className="mb-1 flex h-9 w-9 items-center justify-center rounded-md">
                                <AppLogoIcon className="size-9 fill-current text-[var(--foreground)] dark:text-white" />
                            </div>
                            <span className="sr-only">{t('auth.back_home')}</span>
                        </Link>

                        <Heading variant="centered" title={title} {...(description !== undefined && { description })} />
                    </div>
                    {children}
                </div>
            </div>
        </div>
    );
}
