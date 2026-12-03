import { Monitor, Moon, Sun } from 'lucide-react';

import AppearanceTrigger from '@/components/appearance-trigger';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuRadioGroup,
    DropdownMenuRadioItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { useAppearance, type Appearance } from '@/hooks/use-appearance';
import { useT } from '@/i18n';

/** The light / dark / system menu itself; `AppearanceMenu` imports it on first use, so radix menus stay out of page load. */
export default function AppearanceMenuDropdown({ defaultOpen = false }: { defaultOpen?: boolean }) {
    const t = useT();
    const { appearance, updateAppearance } = useAppearance();

    return (
        <DropdownMenu defaultOpen={defaultOpen}>
            <DropdownMenuTrigger asChild>
                <AppearanceTrigger />
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end">
                <DropdownMenuRadioGroup
                    value={appearance}
                    onValueChange={(value) => updateAppearance(value as Appearance)}
                >
                    <DropdownMenuRadioItem value="light">
                        <Sun /> {t('appearance.light')}
                    </DropdownMenuRadioItem>
                    <DropdownMenuRadioItem value="dark">
                        <Moon /> {t('appearance.dark')}
                    </DropdownMenuRadioItem>
                    <DropdownMenuRadioItem value="system">
                        <Monitor /> {t('appearance.system')}
                    </DropdownMenuRadioItem>
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    );
}
