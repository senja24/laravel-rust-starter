import { Link } from '@inertiajs/react';
import { ChevronLeft, ChevronRight } from 'lucide-react';
import { cn } from '@/lib/utils';

import { buttonVariants } from '@/components/ui/button';
import { useT } from '@/i18n';
import type { PageLink } from '@/types';

/** `only` makes page changes partial reloads of those props. */
export default function Pagination({ links, only }: { links: PageLink[]; only?: string[] }) {
    const t = useT();

    if (!links.some((link) => link.url !== null && !link.active)) {
        return null;
    }

    return (
        <nav aria-label={t('blog.pagination.label')}>
            <ul className="flex flex-wrap items-center gap-1">
                {links.map((link, index) => {
                    // The first and last entries are always Previous and Next (pagination.md); their server labels contain HTML entities, so translate them instead.
                    const label =
                        index === 0
                            ? t('blog.pagination.prev')
                            : index === links.length - 1
                              ? t('blog.pagination.next')
                              : (link.page ?? link.label);

                    return (
                        <li key={`${index}-${link.label}`}>
                            {link.url === null ? (
                                <span
                                    aria-disabled="true"
                                    className={cn(buttonVariants({ variant: 'ghost', size: 'sm' }), 'opacity-50')}
                                >
                                    {index === 0 && <ChevronLeft aria-hidden="true" />}
                                    {label}
                                    {index === links.length - 1 && <ChevronRight aria-hidden="true" />}
                                </span>
                            ) : (
                                <Link
                                    href={link.url}
                                    prefetch
                                    preserveScroll
                                    {...(only !== undefined && { only })}
                                    aria-current={link.active ? 'page' : undefined}
                                    className={buttonVariants({
                                        variant: link.active ? 'default' : 'outline',
                                        size: 'sm',
                                    })}
                                >
                                    {index === 0 && <ChevronLeft aria-hidden="true" />}
                                    {label}
                                    {index === links.length - 1 && <ChevronRight aria-hidden="true" />}
                                </Link>
                            )}
                        </li>
                    );
                })}
            </ul>
        </nav>
    );
}
