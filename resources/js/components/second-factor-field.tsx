import type { ReactNode } from 'react';

import FormField from '@/components/form-field';
import OtpField from '@/components/otp-field';
import { Button } from '@/components/ui/button';
import type { SecondFactorState } from '@/hooks/use-second-factor';
import { useT } from '@/i18n';

type Props = {
    state: SecondFactorState;
    /** Prefix for the field ids, unique on the page. */
    id: string;
    /** Raw server error for either field; translated by the field. */
    error: string | undefined;
    disabled: boolean;
    codeHint?: ReactNode;
    autoFocus?: boolean;
};

/** The authenticator code, or a recovery code behind a toggle, as the login challenge asks for them. */
export default function SecondFactorField({ state, id, error, disabled, codeHint, autoFocus = false }: Props) {
    const t = useT();

    return (
        <div className="space-y-2">
            {state.useRecovery ? (
                <FormField
                    id={`${id}-recovery-code`}
                    label={t('settings.second_factor.recovery_label')}
                    hint={t('settings.second_factor.recovery_hint')}
                    error={error}
                    type="text"
                    autoComplete="off"
                    autoCapitalize="off"
                    spellCheck={false}
                    placeholder={t('auth.two_factor.recovery_placeholder')}
                    required
                    autoFocus={autoFocus}
                    value={state.recoveryCode}
                    onChange={(event) => state.setRecoveryCode(event.target.value)}
                />
            ) : (
                <OtpField
                    id={`${id}-code`}
                    value={state.code}
                    onChange={state.setCode}
                    readOnly={disabled}
                    error={error}
                    hint={codeHint ?? t('settings.second_factor.code_hint')}
                    autoFocus={autoFocus}
                />
            )}
            <Button type="button" variant="link" className="h-auto p-0" onClick={state.toggle} disabled={disabled}>
                {state.useRecovery ? t('settings.second_factor.use_code') : t('settings.second_factor.use_recovery')}
            </Button>
        </div>
    );
}
