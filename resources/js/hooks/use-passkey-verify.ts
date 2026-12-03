import { router, useHttp } from '@inertiajs/react';
import { useCallback, useEffect, useRef, useState } from 'react';

import {
    firstErrorKey,
    getPasskey,
    isCancellation,
    isWebAuthnSupported,
    webAuthnErrorKey,
    type RequestChallenge,
} from '@/lib/webauthn';

const OPTIONS_URL = '/passkeys/login/options';
const LOGIN_URL = '/passkeys/login';

export type UsePasskeyVerifyReturn = {
    verify: () => Promise<void>;
    isLoading: boolean;
    error: string | null;
    cancelled: boolean;
    isSupported: boolean;
};

function hasUnsafeChar(path: string): boolean {
    if (path.includes('\\')) {
        return true;
    }

    for (let i = 0; i < path.length; i++) {
        const code = path.charCodeAt(i);

        if (code <= 0x1f || code === 0x7f) {
            return true;
        }
    }

    return false;
}

/** Only same-origin absolute paths are followed; anything else (protocol-relative, backslash, full URL) goes home. */
function safeRedirect(path: unknown): string {
    if (typeof path !== 'string' || !/^\/(?!\/)/.test(path) || hasUnsafeChar(path)) {
        return '/';
    }

    const url = new URL(path, window.location.origin);

    return url.origin === window.location.origin ? url.pathname + url.search + url.hash : '/';
}

/** Usernameless sign-in: the browser offers every passkey it holds for this site. */
export function usePasskeyVerify(): UsePasskeyVerifyReturn {
    const optionsHttp = useHttp<Record<string, never>, RequestChallenge>();
    const loginHttp = useHttp<Record<string, never>, { redirect: string }>();
    const { post: postOptions, cancel: cancelOptions } = optionsHttp;
    const { post: postLogin, transform, cancel: cancelLogin } = loginHttp;
    const [isLoading, setIsLoading] = useState(false);
    const [error, setError] = useState<string | null>(null);
    const [cancelled, setCancelled] = useState(false);
    const [isSupported] = useState(isWebAuthnSupported);
    const controllerRef = useRef<AbortController | null>(null);
    const inFlightRef = useRef(false);
    const mountedRef = useRef(true);

    useEffect(() => {
        mountedRef.current = true;

        return () => {
            mountedRef.current = false;
            controllerRef.current?.abort();
            controllerRef.current = null;
            cancelOptions();
            cancelLogin();
        };
    }, [cancelOptions, cancelLogin]);

    const verify = useCallback(async (): Promise<void> => {
        if (inFlightRef.current) {
            return;
        }

        inFlightRef.current = true;

        const controller = new AbortController();
        const { signal } = controller;
        let succeeded = false;
        const resetAfterFailedVisit = () => {
            if (mountedRef.current) {
                inFlightRef.current = false;
                setIsLoading(false);
            }
        };

        controllerRef.current = controller;

        let rejected: string | null = null;
        const callbacks = {
            onError: (errors: Record<string, string | string[]>) => {
                rejected = firstErrorKey(errors);
            },
        };

        setIsLoading(true);
        setError(null);
        setCancelled(false);

        try {
            const options = await postOptions(OPTIONS_URL, callbacks);

            if (signal.aborted) {
                return;
            }

            if (!options) {
                setError(rejected ?? 'error.passkey_failed');
                return;
            }

            const credential = await getPasskey(options, signal);

            if (signal.aborted) {
                return;
            }

            transform(() => ({ ...(credential as object) }));
            const result = await postLogin(LOGIN_URL, callbacks);

            if (signal.aborted) {
                return;
            }

            if (!result) {
                setError(rejected ?? 'error.passkey_failed');
                return;
            }

            succeeded = true;
            // The login was a fetch, so the global non-GET flush never ran; drop pages prefetched while signed out.
            router.flushAll();
            router.visit(safeRedirect(result.redirect), {
                onError: resetAfterFailedVisit,
                onCancel: resetAfterFailedVisit,
            });
        } catch (caught) {
            if (signal.aborted) {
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

                if (!succeeded) {
                    inFlightRef.current = false;
                    setIsLoading(false);
                }
            }
        }
    }, [postOptions, postLogin, transform]);

    return { verify, isLoading, error, cancelled, isSupported };
}
