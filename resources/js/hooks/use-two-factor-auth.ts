import { router, useHttp } from '@inertiajs/react';
import { useCallback, useEffect, useRef, useState } from 'react';

import type { TKey } from '@/i18n';
import type { RecoveryCodes, TwoFactorSetup } from '@/types/settings';

export const OTP_MAX_LENGTH = 6;

export type UseTwoFactorAuthReturn = {
    setup: TwoFactorSetup | null;
    recoveryCodes: RecoveryCodes;
    setupError: TKey | null;
    recoveryError: TKey | null;
    clearSetupData: () => void;
    clearRecoveryCodes: () => void;
    clearTwoFactorAuthData: () => void;
    fetchSetupData: () => Promise<void>;
    fetchRecoveryCodes: () => Promise<void>;
};

const SETUP_URL = '/settings/security/two-factor/setup';
const RECOVERY_CODES_URL = '/settings/security/two-factor/recovery-codes';

/**
 * JSON calls go through Inertia's `useHttp` (XHR client): it sends `Accept: application/json` without `X-Inertia`
 * and the `X-XSRF-TOKEN` header from the cookie. Secrets and recovery codes only ever live in this hook's state.
 */
export function useTwoFactorAuth(): UseTwoFactorAuthReturn {
    const setupHttp = useHttp<Record<string, never>, TwoFactorSetup>();
    const codesHttp = useHttp<Record<string, never>, RecoveryCodes>();
    const { get: getSetup } = setupHttp;
    const { get: getCodes } = codesHttp;
    const { cancel: cancelSetup } = setupHttp;
    const { cancel: cancelCodes } = codesHttp;
    const setupRequestId = useRef(0);
    const codesRequestId = useRef(0);

    const [setup, setSetup] = useState<TwoFactorSetup | null>(null);
    const [recoveryCodes, setRecoveryCodes] = useState<RecoveryCodes>([]);
    const [setupError, setSetupError] = useState<TKey | null>(null);
    const [recoveryError, setRecoveryError] = useState<TKey | null>(null);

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
        setRecoveryError(null);
    }, [cancelCodes]);

    const clearTwoFactorAuthData = useCallback((): void => {
        setupRequestId.current += 1;
        codesRequestId.current += 1;
        cancelSetup();
        cancelCodes();
        setSetup(null);
        setSetupError(null);
        setRecoveryCodes([]);
        setRecoveryError(null);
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

    const fetchRecoveryCodes = useCallback(async (): Promise<void> => {
        let stale = false;
        codesRequestId.current += 1;
        const requestId = codesRequestId.current;
        const isCurrent = () => requestId === codesRequestId.current;
        setRecoveryError(null);

        try {
            const data = await getCodes(RECOVERY_CODES_URL, {
                onHttpException: (response) => {
                    if (!isCurrent()) {
                        return;
                    }
                    if (response.status === 423) {
                        stale = true;
                        router.visit('/confirm-password');
                    }
                },
            });
            if (isCurrent()) {
                setRecoveryCodes(data ?? []);
                if (!data) {
                    setRecoveryError('settings.recovery.failed');
                }
            }
        } catch {
            if (!isCurrent()) {
                return;
            }
            setRecoveryCodes([]);
            if (!stale) {
                setRecoveryError('settings.recovery.failed');
            }
        }
    }, [getCodes]);

    return {
        setup,
        recoveryCodes,
        setupError,
        recoveryError,
        clearSetupData,
        clearRecoveryCodes,
        clearTwoFactorAuthData,
        fetchSetupData,
        fetchRecoveryCodes,
    };
}
