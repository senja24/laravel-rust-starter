import { Feather, PenSquare, ShieldCheck, User, type LucideIcon } from 'lucide-react';

import type { TKey } from '@/i18n';
import type { Role } from '@/types';

export const roleLabels: Record<Role, TKey> = {
    admin: 'admin.role.admin',
    editor: 'admin.role.editor',
    writer: 'admin.role.writer',
    member: 'admin.role.member',
};

export const roleIcons: Record<Role, LucideIcon> = {
    admin: ShieldCheck,
    editor: PenSquare,
    writer: Feather,
    member: User,
};
