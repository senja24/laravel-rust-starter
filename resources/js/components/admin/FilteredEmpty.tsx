import { SearchXIcon, XIcon } from 'lucide-react';

import EmptyState from '@/components/admin/EmptyState';
import { Button } from '@/components/ui/button';
import { useT } from '@/i18n';

export function ClearFiltersButton({ onClear }: { onClear: () => void }) {
    const t = useT();

    return (
        <Button type="button" variant="ghost" className="h-9" onClick={onClear}>
            <XIcon aria-hidden="true" />
            {t('admin.table.clear_filters')}
        </Button>
    );
}

export default function FilteredEmpty({ onClear }: { onClear: () => void }) {
    const t = useT();

    return (
        <EmptyState
            icon={SearchXIcon}
            title={t('admin.table.no_results')}
            description={t('admin.table.no_results_description')}
        >
            <Button type="button" variant="outline" onClick={onClear}>
                <XIcon aria-hidden="true" />
                {t('admin.table.clear_filters')}
            </Button>
        </EmptyState>
    );
}
