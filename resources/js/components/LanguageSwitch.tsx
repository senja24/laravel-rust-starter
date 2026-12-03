import { router, usePage } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import { useT } from '@/i18n';
import { cn } from '@/lib/utils';
import type { Locale } from '@/types';

const options: { locale: Locale; label: string }[] = [
    { locale: 'id', label: 'ID' },
    { locale: 'en', label: 'EN' },
];

export default function LanguageSwitch({ className }: { className?: string }) {
    const t = useT();
    const current: Locale = usePage().props.locale === 'en' ? 'en' : 'id';

    function switchTo(locale: Locale) {
        if (locale === current) {
            return;
        }

        router.post('/locale', { locale }, { preserveScroll: true });
    }

    return (
        <div
            role="group"
            aria-label={t('common.language')}
            className={cn('inline-flex items-center rounded-full border border-border bg-muted/40 p-0.5', className)}
        >
            {options.map((option) => {
                const active = option.locale === current;

                return (
                    <Button
                        key={option.locale}
                        type="button"
                        variant="ghost"
                        size="xs"
                        lang={option.locale}
                        aria-pressed={active}
                        onClick={() => switchTo(option.locale)}
                        className={cn(
                            'h-auto rounded-full px-2.5 py-1 tracking-wide',
                            active
                                ? 'bg-foreground text-background hover:bg-foreground hover:text-background'
                                : 'text-muted-foreground hover:bg-transparent hover:text-foreground',
                        )}
                    >
                        {option.label}
                    </Button>
                );
            })}
        </div>
    );
}
