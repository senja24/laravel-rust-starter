import { router, useHttp } from '@inertiajs/react';
import { useCallback, useEffect, useRef, useState } from 'react';
import { toast } from '@/lib/toast';

import { tr, type TKey } from '@/i18n';
import {
    createPasskey,
    firstErrorKey,
    isCancellation,
    isWebAuthnSupported,
    webAuthnErrorKey,
    type CreationChallenge,
} from '@/lib/webauthn';
import type { Locale } from '@/types';
import type { SecondFactor } from '@/types/settings';

const OPTIONS_URL = '/settings/security/passkeys/options';
const STORE_URL = '/settings/security/passkeys';

export type UsePasskeyRegisterReturn = {
    register: (name: string, secondFactor?: SecondFactor) => Promise<void>;
    /** Aborts a pending ceremony and clears any error or hint, e.g. when the form closes. */
    cancel: () => void;
    isLoading: boolean;
    /** True while the credential is being sent to the server; the ceremony can no longer be cancelled safely. */
    storing: boolean;
    error: string | null;
    /** A rejected authentication or recovery code, shown on that field. */
    codeError: string | null;
    cancelled: boolean;
    isSupported: boolean;
};

/**
 * Registers a passkey: fetch options, let the authenticator create the credential, then send it
 * with its name. `useHttp` resolves `undefined` on a 422, so an empty result counts as a failure.
 * A 423 means the password confirmation went stale.
 */
export function usePasskeyRegister({
    onSuccess,
    locale,
}: {
    onSuccess: () => void;
    locale: Locale;
}): UsePasskeyRegisterReturn {
    const optionsHttp = useHttp<Record<string, never>, CreationChallenge>();
    const storeHttp = useHttp<Record<string, never>, { toast: TKey }>();
    const { post: postOptions, transform: transformOptions, cancel: cancelOptions } = optionsHttp;
    const { post: postStore, transform, cancel: cancelStore } = storeHttp;
    const [isLoading, setIsLoading] = useState(false);
    const [storing, setStoring] = useState(false);
    const [error, setError] = useState<string | null>(null);
    const [codeError, setCodeError] = useState<string | null>(null);
    const [cancelled, setCancelled] = useState(false);
    const [isSupported] = useState(isWebAuthnSupported);
    const controllerRef = useRef<AbortController | null>(null);
    const inFlightRef = useRef(false);

    const cancel = useCallback(() => {
        controllerRef.current?.abort();
        controllerRef.current = null;
        inFlightRef.current = false;
        cancelOptions();
        cancelStore();
        setIsLoading(false);
        setStoring(false);
        setError(null);
        setCodeError(null);
        setCancelled(false);
    }, [cancelOptions, cancelStore]);

    useEffect(() => {
        return () => {
            controllerRef.current?.abort();
            controllerRef.current = null;
            cancelOptions();
            cancelStore();
        };
    }, [cancelOptions, cancelStore]);

    const register = useCallback(
        async (name: string, secondFactor?: SecondFactor): Promise<void> => {
            if (inFlightRef.current) {
                return;
            }

            inFlightRef.current = true;

            const controller = new AbortController();
            const { signal } = controller;

            controllerRef.current = controller;

            let stale = false;
            let rejected: string | null = null;
            let rejectedField = null as string | null;
            const callbacks = {
                // Inertia rethrows after onHttpException, so the catch below runs and `stale` suppresses its error.
                onHttpException: (response: { status: number }) => {
                    if (response.status === 423) {
                        stale = true;
                        router.visit('/confirm-password');
                    }
                },
                onError: (errors: Record<string, string | string[]>) => {
                    rejected = firstErrorKey(errors);
                    rejectedField = Object.keys(errors)[0] ?? null;
                },
            };

            setIsLoading(true);
            setError(null);
            setCodeError(null);
            setCancelled(false);

            try {
                transformOptions(() => ({ ...secondFactor }));
                const options = await postOptions(OPTIONS_URL, callbacks);

                if (signal.aborted) {
                    return;
                }

                if (!options) {
                    if (rejectedField === 'code' || rejectedField === 'recovery_code') {
                        setCodeError(rejected ?? 'error.two_factor_invalid');
                    } else {
                        setError(rejected ?? 'error.passkey_failed');
                    }
                    return;
                }

                const credential = await createPasskey(options, signal);

                if (signal.aborted) {
                    return;
                }

                transform(() => ({ name, credential }));
                setStoring(true);
                const result = await postStore(STORE_URL, callbacks);

                if (signal.aborted) {
                    return;
                }

                if (!result) {
                    setError(rejected ?? 'error.passkey_failed');
                    return;
                }

                toast(tr(result.toast, locale));
                // Saved by a fetch, so the global non-GET flush never ran; drop prefetched pages too.
                router.flushAll();
                onSuccess();
            } catch (caught) {
                if (signal.aborted || stale) {
                    return;
                }

                if (isCancellation(caught)) {
                    setCancelled(true);
                } else {
                    setError(webAuthnErrorKey(caught));
                }
            } finally {
                if (controllerRef.current === controller) {
                    controllerRef.current = null;
                    inFlightRef.current = false;
                    setIsLoading(false);
                    setStoring(false);
                }
            }
        },
        [postOptions, transformOptions, postStore, transform, onSuccess, locale],
    );

    return { register, cancel, isLoading, storing, error, codeError, cancelled, isSupported };
}
