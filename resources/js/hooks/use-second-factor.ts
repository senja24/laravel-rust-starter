import { useCallback, useState } from 'react';

import { OTP_MAX_LENGTH } from '@/hooks/use-two-factor-auth';
import type { SecondFactor } from '@/types/settings';

export type SecondFactorState = {
    useRecovery: boolean;
    code: string;
    recoveryCode: string;
    setCode: (value: string) => void;
    setRecoveryCode: (value: string) => void;
    toggle: () => void;
    /** The answer to send: exactly one of the authenticator code or the recovery code. */
    value: SecondFactor;
    /** True until the active field holds a complete answer. */
    missing: boolean;
    /** Empties both fields; call after every attempt, since the server uses a code up even when the action fails. */
    clear: () => void;
    /** Empties both fields and returns to the authenticator code. */
    reset: () => void;
};

export function useSecondFactor(): SecondFactorState {
    const [useRecovery, setUseRecovery] = useState(false);
    const [code, setCode] = useState('');
    const [recoveryCode, setRecoveryCode] = useState('');

    const clear = useCallback(() => {
        setCode('');
        setRecoveryCode('');
    }, []);

    const reset = useCallback(() => {
        clear();
        setUseRecovery(false);
    }, [clear]);

    const toggle = useCallback(() => {
        clear();
        setUseRecovery((current) => !current);
    }, [clear]);

    return {
        useRecovery,
        code,
        recoveryCode,
        setCode,
        setRecoveryCode,
        toggle,
        value: useRecovery ? { recovery_code: recoveryCode.trim() } : { code },
        missing: useRecovery ? !recoveryCode.trim() : code.length < OTP_MAX_LENGTH,
        clear,
        reset,
    };
}
