import { REGEXP_ONLY_DIGITS } from 'input-otp';

import { Field } from '@/components/form-field';
import { InputOTP, InputOTPGroup, InputOTPSlot } from '@/components/ui/input-otp';
import { OTP_MAX_LENGTH } from '@/hooks/use-two-factor-auth';
import { useT } from '@/i18n';

type Props = {
    value: string;
    onChange: (value: string) => void;
    readOnly: boolean;
    error: string | undefined;
    className?: string;
};

/** One-time code entry: a visually hidden label, the six-slot input and its error. */
export default function OtpField({ value, onChange, readOnly, error, className }: Props) {
    const t = useT();

    return (
        <Field
            id="code"
            label={t('settings.two_factor.code_label')}
            labelClassName="sr-only"
            error={error}
            className={className}
        >
            {(control) => (
                <InputOTP
                    {...control}
                    name="code"
                    maxLength={OTP_MAX_LENGTH}
                    value={value}
                    onChange={onChange}
                    readOnly={readOnly}
                    pattern={REGEXP_ONLY_DIGITS}
                    inputMode="numeric"
                    autoComplete="one-time-code"
                    autoFocus
                >
                    <InputOTPGroup>
                        {Array.from({ length: OTP_MAX_LENGTH }, (_, index) => (
                            <InputOTPSlot key={index} index={index} />
                        ))}
                    </InputOTPGroup>
                </InputOTP>
            )}
        </Field>
    );
}
