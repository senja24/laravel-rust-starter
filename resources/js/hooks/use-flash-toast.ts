import { usePage } from '@inertiajs/react';
import { useEffect } from 'react';
import { toast } from 'sonner';

import { tr } from '@/i18n';

/** Shows the `toast` flash message, translating it when it is a known dictionary key. */
export function useFlashToast(): void {
    const { props, flash } = usePage();
    const locale = props.locale;

    useEffect(() => {
        // Inertia defaults a missing flash to {}, but read defensively so a malformed page never breaks the layout.
        const message = flash?.toast;

        if (typeof message === 'string') {
            toast(tr(message, locale));
        }
    }, [flash, locale]);
}
