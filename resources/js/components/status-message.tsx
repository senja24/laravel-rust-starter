import { usePage } from '@inertiajs/react';

import InputError from '@/components/input-error';
import { tr } from '@/i18n';
import { cn } from '@/lib/utils';

/** Renders the shared `status` flash through tr(); `error.*` keys are styled as errors. */
export default function StatusMessage({ className }: { className?: string }) {
    const { status, locale } = usePage().props;

    const isError = Boolean(status?.startsWith('error.'));

    return (
        <div
            role="status"
            className={cn(
                status ? 'text-center text-sm font-medium' : 'sr-only',
                isError ? 'text-red-600 dark:text-red-400' : 'text-green-600 dark:text-green-400',
                status && className,
            )}
        >
            {status ? isError ? <InputError message={tr(status, locale)} /> : tr(status, locale) : null}
        </div>
    );
}
