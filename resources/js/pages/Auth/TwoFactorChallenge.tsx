import { useForm } from '@inertiajs/react';
import { ShieldCheck } from 'lucide-react';
import { useState, type FormEvent } from 'react';

import FormField from '@/components/form-field';
import OtpField from '@/components/otp-field';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { useT } from '@/i18n';
import AuthLayout from '@/layouts/auth-layout';

export default function AuthTwoFactorChallenge() {
    const t = useT();
    const [useRecovery, setUseRecovery] = useState(false);
    const form = useForm({ code: '', recovery_code: '' });

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        // The server expects exactly one of code / recovery_code.
        form.transform((data) => (useRecovery ? { recovery_code: data.recovery_code } : { code: data.code }));
        form.post('/two-factor-challenge', { onError: () => form.reset('code', 'recovery_code') });
    }

    function toggleMode() {
        setUseRecovery(!useRecovery);
        form.reset();
        form.clearErrors();
    }

    return (
        <AuthLayout
            title={useRecovery ? t('auth.two_factor.recovery_title') : t('auth.two_factor.title')}
            description={useRecovery ? t('auth.two_factor.recovery_subtitle') : t('auth.two_factor.subtitle')}
        >
            <form onSubmit={submit} className="flex flex-col gap-4">
                {useRecovery ? (
                    <FormField
                        id="recovery_code"
                        label={t('auth.two_factor.recovery_label')}
                        labelClassName="sr-only"
                        error={form.errors.recovery_code}
                        type="text"
                        autoComplete="off"
                        autoCapitalize="off"
                        spellCheck={false}
                        placeholder={t('auth.two_factor.recovery_placeholder')}
                        required
                        autoFocus
                        value={form.data.recovery_code}
                        onChange={(event) => form.setData('recovery_code', event.target.value)}
                    />
                ) : (
                    <OtpField
                        value={form.data.code}
                        onChange={(value) => form.setData('code', value)}
                        readOnly={form.processing}
                        error={form.errors.code}
                        className="justify-items-center gap-3 text-center"
                    />
                )}

                <Button type="submit" className="w-full" disabled={form.processing}>
                    {form.processing ? <Spinner /> : <ShieldCheck aria-hidden="true" />}
                    {t('auth.two_factor.submit')}
                </Button>

                <div className="text-center text-sm text-muted-foreground">
                    <span>{t('auth.two_factor.or_you_can')} </span>
                    <Button
                        type="button"
                        variant="link"
                        className="h-auto p-0 text-foreground decoration-neutral-300 dark:decoration-neutral-500"
                        onClick={toggleMode}
                    >
                        {useRecovery ? t('auth.two_factor.use_code') : t('auth.two_factor.use_recovery')}
                    </Button>
                </div>
            </form>
        </AuthLayout>
    );
}
