import { Link, router, usePage } from '@inertiajs/react';
import { LayoutDashboard, Newspaper, LogIn, LogOut, UserPlus, UserRound } from 'lucide-react';
import type { ReactNode } from 'react';

import AppLogoIcon from '@/components/app-logo-icon';
import AppearanceMenu from '@/components/appearance-menu';
import LanguageSwitch from '@/components/LanguageSwitch';
import TextLink from '@/components/text-link';
import LazyToaster from '@/components/lazy-toaster';
import { useFlashToast } from '@/hooks/use-flash-toast';
import { useDocumentLang, useT } from '@/i18n';

const linkClass =
    'inline-flex items-center gap-1.5 rounded-sm border whitespace-nowrap px-5 py-1.5 text-sm leading-normal text-foreground outline-none focus-visible:ring-2 focus-visible:ring-ring';
const ghostLinkClass = `${linkClass} border-transparent hover:border-[#19140035] dark:hover:border-[#3E3E3A]`;
const outlineLinkClass = `${linkClass} border-[#19140035] hover:border-[#1915014a] dark:border-[#3E3E3A] dark:hover:border-[#62605b]`;

export default function PublicLayout({ children }: { children: ReactNode }) {
    const t = useT();
    const { name, auth } = usePage().props;
    const user = auth.user;
    const canAccessAdmin = user?.can.access_admin === true;

    useDocumentLang();
    useFlashToast();

    return (
        <div className="flex min-h-screen flex-col bg-background text-foreground">
            <LazyToaster />
            <a
                href="#main"
                className="sr-only rounded-md bg-foreground px-3 py-2 text-sm text-background focus:not-sr-only focus:fixed focus:top-3 focus:left-3 focus:z-[60]"
            >
                {t('common.skip_to_content')}
            </a>

            <header className="mx-auto w-full max-w-5xl p-6 text-sm lg:px-8">
                <div className="flex flex-wrap items-center justify-between gap-x-4 gap-y-3">
                    <Link
                        href="/"
                        prefetch
                        className="flex items-center gap-2 rounded-md font-medium outline-none focus-visible:ring-2 focus-visible:ring-ring"
                    >
                        <span className="flex size-8 items-center justify-center rounded-md bg-primary text-primary-foreground">
                            <AppLogoIcon className="size-5 fill-current" />
                        </span>
                        <span>{name}</span>
                    </Link>

                    <nav aria-label={t('nav.main')} className="flex flex-wrap items-center justify-end gap-2 sm:gap-3">
                        <Link href="/blog" prefetch className={ghostLinkClass}>
                            <Newspaper className="size-4" aria-hidden="true" />
                            {t('nav.blog')}
                        </Link>
                        <LanguageSwitch />
                        <AppearanceMenu />
                        {canAccessAdmin && (
                            <Link href="/admin" prefetch className={outlineLinkClass}>
                                <LayoutDashboard className="size-4" aria-hidden="true" />
                                {t('nav.dashboard')}
                            </Link>
                        )}
                        {user ? (
                            <>
                                <Link href="/settings/profile" prefetch className={ghostLinkClass}>
                                    <UserRound className="size-4" aria-hidden="true" />
                                    {t('nav.settings')}
                                </Link>
                                <Link
                                    href="/logout"
                                    method="post"
                                    as="button"
                                    className={ghostLinkClass}
                                    onClick={() => router.flushAll()}
                                >
                                    <LogOut className="size-4" aria-hidden="true" />
                                    {t('nav.logout')}
                                </Link>
                            </>
                        ) : (
                            <>
                                <Link href="/login" prefetch className={ghostLinkClass}>
                                    <LogIn className="size-4" aria-hidden="true" />
                                    {t('nav.login')}
                                </Link>
                                <Link href="/register" prefetch className={outlineLinkClass}>
                                    <UserPlus className="size-4" aria-hidden="true" />
                                    {t('nav.signup')}
                                </Link>
                            </>
                        )}
                    </nav>
                </div>
            </header>

            <main id="main" className="flex-1">
                {children}
            </main>

            <footer className="mt-16 border-t">
                <div className="mx-auto flex max-w-5xl flex-col gap-6 px-6 py-10 text-sm lg:px-8">
                    <div className="flex flex-col gap-6 sm:flex-row sm:items-start sm:justify-between">
                        <Link href="/" prefetch className="flex w-fit items-center gap-2 rounded-md font-medium">
                            <span className="flex size-8 items-center justify-center rounded-md bg-primary text-primary-foreground">
                                <AppLogoIcon className="size-5 fill-current" />
                            </span>
                            <span>{name}</span>
                        </Link>
                        <ul className="flex flex-wrap gap-x-6 gap-y-2 text-muted-foreground">
                            <li>
                                <Link href="/blog" prefetch className="hover:text-foreground">
                                    {t('nav.blog')}
                                </Link>
                            </li>
                            {!user && (
                                <>
                                    <li>
                                        <Link href="/login" prefetch className="hover:text-foreground">
                                            {t('nav.login')}
                                        </Link>
                                    </li>
                                    <li>
                                        <Link href="/register" prefetch className="hover:text-foreground">
                                            {t('nav.signup')}
                                        </Link>
                                    </li>
                                </>
                            )}
                        </ul>
                    </div>
                    <div className="flex flex-col gap-1 border-t pt-6 text-xs text-muted-foreground sm:flex-row sm:justify-between">
                        <p>
                            &copy; {new Date().getUTCFullYear()} {name}. {t('footer.copyright')}
                        </p>
                        <p>
                            {t('footer.built_by')}{' '}
                            <TextLink href="https://jajandigital.id" external>
                                {t('footer.built_by_name')}
                            </TextLink>
                        </p>
                    </div>
                </div>
            </footer>
        </div>
    );
}
