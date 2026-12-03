import { Badge } from '@/components/ui/badge';
import { useT } from '@/i18n';
import { roleIcons, roleLabels } from '@/lib/roles';
import type { Role } from '@/types';

export default function RoleBadge({
    role,
    variant = 'outline',
}: {
    role: Role;
    variant?: 'default' | 'secondary' | 'outline';
}) {
    const t = useT();

    return (
        <Badge variant={variant} icon={roleIcons[role]}>
            {t(roleLabels[role])}
        </Badge>
    );
}
