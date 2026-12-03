import { Moon, Sun } from 'lucide-react';
import type { ComponentProps } from 'react';

import { Button } from '@/components/ui/button';
import { useAppearance } from '@/hooks/use-appearance';
import { useT } from '@/i18n';

/** The appearance icon button; the lightweight stand-in and the real dropdown trigger render the same markup. */
export default function AppearanceTrigger(props: ComponentProps<typeof Button>) {
    const t = useT();
    const { resolvedAppearance } = useAppearance();

    return (
        <Button variant="ghost" size="icon" aria-label={t('common.toggle_appearance')} {...props}>
            {resolvedAppearance === 'dark' ? <Moon /> : <Sun />}
        </Button>
    );
}
