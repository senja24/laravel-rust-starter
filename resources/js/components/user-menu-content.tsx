import { Link, router, usePage } from '@inertiajs/react';
import { Languages, LogOut, Monitor, Moon, Palette, Settings, Sun } from 'lucide-react';

import {
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuRadioGroup,
    DropdownMenuRadioItem,
    DropdownMenuSeparator,
    DropdownMenuSub,
    DropdownMenuSubContent,
    DropdownMenuSubTrigger,
} from '@/components/ui/dropdown-menu';
import RoleBadge from '@/components/role-badge';
import { UserInfo } from '@/components/user-info';
import { useAppearance, type Appearance } from '@/hooks/use-appearance';
import { useT } from '@/i18n';
import type { AuthUser, Locale } from '@/types';

export function UserMenuContent({ user }: { user: AuthUser }) {
    const t = useT();
    const { appearance, updateAppearance } = useAppearance();
    const current: Locale = usePage().props.locale === 'en' ? 'en' : 'id';

    function switchLocale(locale: string) {
        if (locale !== current && (locale === 'id' || locale === 'en')) {
            router.post('/locale', { locale }, { preserveScroll: true });
        }
    }

    return (
        <>
            <DropdownMenuLabel className="p-0 font-normal">
                <div className="flex items-center gap-2 px-1 py-1.5 text-left text-sm">
                    <UserInfo user={user} showEmail={true} />
                </div>
                <div className="px-1 pb-1.5">
                    <RoleBadge role={user.role} />
                </div>
            </DropdownMenuLabel>
            <DropdownMenuSeparator />
            <DropdownMenuGroup>
                <DropdownMenuItem asChild>
                    <Link className="w-full cursor-pointer" href="/settings/profile" prefetch>
                        <Settings />
                        {t('nav.settings')}
                    </Link>
                </DropdownMenuItem>
                <DropdownMenuSub>
                    <DropdownMenuSubTrigger>
                        <Palette />
                        {t('appearance.label')}
                    </DropdownMenuSubTrigger>
                    <DropdownMenuSubContent>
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
                    </DropdownMenuSubContent>
                </DropdownMenuSub>
                <DropdownMenuSub>
                    <DropdownMenuSubTrigger>
                        <Languages />
                        {t('admin.user.language')}
                    </DropdownMenuSubTrigger>
                    <DropdownMenuSubContent>
                        <DropdownMenuRadioGroup value={current} onValueChange={switchLocale}>
                            <DropdownMenuRadioItem value="id">{t('admin.language.id')}</DropdownMenuRadioItem>
                            <DropdownMenuRadioItem value="en">{t('admin.language.en')}</DropdownMenuRadioItem>
                        </DropdownMenuRadioGroup>
                    </DropdownMenuSubContent>
                </DropdownMenuSub>
            </DropdownMenuGroup>
            <DropdownMenuSeparator />
            <DropdownMenuItem asChild>
                <Link
                    className="w-full cursor-pointer"
                    href="/logout"
                    method="post"
                    as="button"
                    onClick={() => router.flushAll()}
                >
                    <LogOut />
                    {t('admin.nav.logout')}
                </Link>
            </DropdownMenuItem>
        </>
    );
}
