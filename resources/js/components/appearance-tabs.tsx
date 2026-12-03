import type { LucideIcon } from 'lucide-react';
import { Monitor, Moon, Sun } from 'lucide-react';
import type { HTMLAttributes } from 'react';

import { Button } from '@/components/ui/button';
import type { Appearance } from '@/hooks/use-appearance';
import { useAppearance } from '@/hooks/use-appearance';
import { useT, type TKey } from '@/i18n';
import { cn } from '@/lib/utils';

const tabs: { value: Appearance; icon: LucideIcon; label: TKey }[] = [
    { value: 'light', icon: Sun, label: 'appearance.light' },
    { value: 'dark', icon: Moon, label: 'appearance.dark' },
    { value: 'system', icon: Monitor, label: 'appearance.system' },
];

export default function AppearanceToggleTab({
    className = '',
    showLabels = true,
    ...props
}: HTMLAttributes<HTMLDivElement> & { showLabels?: boolean }) {
    const t = useT();
    const { appearance, updateAppearance } = useAppearance();

    return (
        <div
            role="group"
            aria-label={t('appearance.label')}
            className={cn('inline-flex gap-1 rounded-lg bg-muted p-1', className)}
            {...props}
        >
            {tabs.map(({ value, icon: Icon, label }) => (
                <Button
                    key={value}
                    type="button"
                    variant="ghost"
                    onClick={() => updateAppearance(value)}
                    aria-pressed={appearance === value}
                    aria-label={showLabels ? undefined : t(label)}
                    className={cn(
                        'h-auto gap-0 rounded-md px-3.5 py-1.5',
                        appearance === value
                            ? 'bg-background text-foreground shadow-xs hover:bg-background dark:hover:bg-background'
                            : 'text-muted-foreground hover:bg-accent hover:text-foreground dark:hover:bg-accent',
                    )}
                >
                    <Icon className={cn('size-4', showLabels && '-ml-1')} />
                    {showLabels && <span className="ml-1.5 text-sm">{t(label)}</span>}
                </Button>
            ))}
        </div>
    );
}
