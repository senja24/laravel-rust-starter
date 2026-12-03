import { CircleCheck, CircleDashed } from 'lucide-react';

import { Badge } from '@/components/ui/badge';
import { useT } from '@/i18n';
import type { AdminPost } from '@/types';

export default function StatusBadge({ status }: { status: AdminPost['status'] }) {
    const t = useT();

    return status === 'published' ? (
        <Badge variant="success" icon={CircleCheck}>
            {t('admin.posts.status.published')}
        </Badge>
    ) : (
        <Badge variant="outline" icon={CircleDashed} className="text-muted-foreground">
            {t('admin.posts.status.draft')}
        </Badge>
    );
}
