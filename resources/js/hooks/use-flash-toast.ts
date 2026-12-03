import { usePage } from '@inertiajs/react';
import { useEffect, useRef } from 'react';

import { tr } from '@/i18n';
import { toast } from '@/lib/toast';

/**
 * Shows the `toast` flash message, translating it when it is a known dictionary key.
 *
 * Every Inertia response replaces `page.flash` (`data.flash ?? {}` in @inertiajs/core), so a partial reload or a
 * filter change brings an empty flash and cannot repeat an old toast. Each flash object is still shown at most once,
 * so a re-render caused by the locale or by anything else that re-runs the effect never replays it.
 */
export function useFlashToast(): void {
    const { props, flash } = usePage();
    const locale = props.locale;
    const shown = useRef(new WeakSet<object>());

    useEffect(() => {
        // Inertia defaults a missing flash to {}, but read defensively so a malformed page never breaks the layout.
        const message = flash?.toast;

        if (typeof message === 'string' && !shown.current.has(flash)) {
            shown.current.add(flash);
            toast(tr(message, locale));
        }
    }, [flash, locale]);
}
