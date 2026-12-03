import { KeyRoundIcon, ShieldCheckIcon } from 'lucide-react';

import { Badge } from '@/components/ui/badge';
import { useT } from '@/i18n';
import type { AdminUser } from '@/types';

/** Whether the user has two-factor on and how many passkeys, so an admin can tell who a reset would affect. */
export default function TwoFactorBadges({ user }: { user: AdminUser }) {
    const t = useT();

    if (!user.two_factor_enabled && user.passkeys_count === 0) {
        return null;
    }

    return (
        <span className="flex flex-wrap gap-1">
            {user.two_factor_enabled && (
                <Badge variant="secondary" icon={ShieldCheckIcon}>
                    {t('admin.users.two_factor_badge')}
                </Badge>
            )}
            {user.passkeys_count > 0 && (
                <Badge variant="outline" icon={KeyRoundIcon}>
                    {user.passkeys_count === 1
                        ? t('admin.users.passkeys_badge_one')
                        : t('admin.users.passkeys_badge').replace('{count}', String(user.passkeys_count))}
                </Badge>
            )}
        </span>
    );
}
