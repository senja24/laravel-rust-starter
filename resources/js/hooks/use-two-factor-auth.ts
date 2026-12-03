import { router, useHttp } from '@inertiajs/react';
import { useCallback, useEffect, useRef, useState } from 'react';

import type { TKey } from '@/i18n';
import type { RecoveryCodes, SecondFactor, TwoFactorSetup } from '@/types/settings';

export const OTP_MAX_LENGTH = 6;

/** `codeError` is a dictionary key for the second-factor field; it is null on success or after a stale password redirect. */
export type RecoveryCodesResult = { ok: boolean; codeError: string | null };

export type UseTwoFactorAuthReturn = {
    setup: TwoFactorSetup | null;
    recoveryCodes: RecoveryCodes;
    setupError: TKey | null;
    clearSetupData: () => void;
    clearRecoveryCodes: () => void;
    clearTwoFactorAuthData: () => void;
    fetchSetupData: () => Promise<void>;
    fetchRecoveryCodes: (secondFactor: SecondFactor) => Promise<RecoveryCodesResult>;
    regenerateRecoveryCodes: (secondFactor: SecondFactor) => Promise<RecoveryCodesResult>;
};

const SETUP_URL = '/settings/security/two-factor/setup';
const RECOVERY_CODES_URL = '/settings/security/two-factor/recovery-codes';
const REVEAL_URL = '/settings/security/two-factor/recovery-codes/reveal';

/**
 * JSON calls go through Inertia's `useHttp` (XHR client): it sends `Accept: application/json` without `X-Inertia`
 * and the `X-XSRF-TOKEN` header from the cookie. Secrets and recovery codes only ever live in this hook's state.
 */
export function useTwoFactorAuth(): UseTwoFactorAuthReturn {
    const setupHttp = useHttp<Record<string, never>, TwoFactorSetup>();
    const codesHttp = useHttp<Record<string, never>, RecoveryCodes>();
    const { get: getSetup } = setupHttp;
    const { post: postCodes, transform: transformCodes } = codesHttp;
    const { cancel: cancelSetup } = setupHttp;
    const { cancel: cancelCodes } = codesHttp;
    const setupRequestId = useRef(0);
    const codesRequestId = useRef(0);

    const [setup, setSetup] = useState<TwoFactorSetup | null>(null);
    const [recoveryCodes, setRecoveryCodes] = useState<RecoveryCodes>([]);
    const [setupError, setSetupError] = useState<TKey | null>(null);

    const clearSetupData = useCallback((): void => {
        setupRequestId.current += 1;
        cancelSetup();
        setSetup(null);
        setSetupError(null);
    }, [cancelSetup]);

    const clearRecoveryCodes = useCallback((): void => {
        codesRequestId.current += 1;
        cancelCodes();
        setRecoveryCodes([]);
    }, [cancelCodes]);

    const clearTwoFactorAuthData = useCallback((): void => {
        setupRequestId.current += 1;
        codesRequestId.current += 1;
        cancelSetup();
        cancelCodes();
        setSetup(null);
        setSetupError(null);
        setRecoveryCodes([]);
    }, [cancelSetup, cancelCodes]);

    useEffect(() => {
        const setupId = setupRequestId;
        const codesId = codesRequestId;

        return () => {
            setupId.current += 1;
            codesId.current += 1;
            cancelSetup();
            cancelCodes();
        };
    }, [cancelSetup, cancelCodes]);

    const fetchSetupData = useCallback(async (): Promise<void> => {
        let stale = false;
        setupRequestId.current += 1;
        const requestId = setupRequestId.current;
        const isCurrent = () => requestId === setupRequestId.current;
        setSetupError(null);

        try {
            const data = await getSetup(SETUP_URL, {
                onHttpException: (response) => {
                    if (response.status === 423 && isCurrent()) {
                        stale = true;
                        router.visit('/confirm-password');
                    }
                },
            });
            if (isCurrent()) {
                setSetup(data ?? null);
                if (!data) {
                    setSetupError('settings.two_factor.setup_failed');
                }
            }
        } catch {
            if (!isCurrent()) {
                return;
            }
            setSetup(null);
            if (!stale) {
                setSetupError('settings.two_factor.setup_failed');
            }
        }
    }, [getSetup]);

    /** Both endpoints take the second factor in the body and answer with the codes, never cached. */
    const requestCodes = useCallback(
        async (url: string, secondFactor: SecondFactor): Promise<RecoveryCodesResult> => {
            let stale = false;
            let rejected = null as Record<string, string | string[]> | null;
            codesRequestId.current += 1;
            const requestId = codesRequestId.current;
            const isCurrent = () => requestId === codesRequestId.current;

            try {
                transformCodes(() => ({ ...secondFactor }));
                const data = await postCodes(url, {
                    onHttpException: (response) => {
                        if (isCurrent() && response.status === 423) {
                            stale = true;
                            router.visit('/confirm-password');
                        }
                    },
                    onError: (errors: Record<string, string | string[]>) => {
                        rejected = errors;
                    },
                });

                if (!isCurrent() || stale) {
                    return { ok: false, codeError: null };
                }

                if (data) {
                    setRecoveryCodes(data);
                    return { ok: true, codeError: null };
                }

                const first = rejected ? Object.values(rejected)[0] : undefined;

                return {
                    ok: false,
                    codeError: (Array.isArray(first) ? first[0] : first) ?? 'settings.recovery.failed',
                };
            } catch {
                return { ok: false, codeError: stale || !isCurrent() ? null : 'settings.recovery.failed' };
            }
        },
        [postCodes, transformCodes],
    );

    const fetchRecoveryCodes = useCallback(
        (secondFactor: SecondFactor) => requestCodes(REVEAL_URL, secondFactor),
        [requestCodes],
    );

    const regenerateRecoveryCodes = useCallback(
        (secondFactor: SecondFactor) => requestCodes(RECOVERY_CODES_URL, secondFactor),
        [requestCodes],
    );

    return {
        setup,
        recoveryCodes,
        setupError,
        clearSetupData,
        clearRecoveryCodes,
        clearTwoFactorAuthData,
        fetchSetupData,
        fetchRecoveryCodes,
        regenerateRecoveryCodes,
    };
}
