import { useForm } from '@inertiajs/react';
import { Mail } from 'lucide-react';
import type { FormEvent } from 'react';

import FormField from '@/components/form-field';
import StatusMessage from '@/components/status-message';
import TextLink from '@/components/text-link';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { useT } from '@/i18n';
import AuthLayout from '@/layouts/auth-layout';

export default function AuthForgotPassword() {
    const t = useT();
    const form = useForm({ email: '' });

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.post('/forgot-password');
    }

    return (
        <AuthLayout title={t('auth.forgot.title')} description={t('auth.forgot.subtitle')}>
            <div className="flex flex-col gap-6">
                <StatusMessage />

                <form onSubmit={submit} className="flex flex-col gap-6">
                    <FormField
                        id="email"
                        label={t('auth.field.email')}
                        error={form.errors.email}
                        type="email"
                        autoComplete="email"
                        placeholder="email@example.com"
                        required
                        autoFocus
                        value={form.data.email}
                        onChange={(event) => form.setData('email', event.target.value)}
                    />

                    <Button
                        type="submit"
                        className="w-full"
                        disabled={form.processing}
                        data-test="email-password-reset-link-button"
                    >
                        {form.processing ? <Spinner /> : <Mail aria-hidden="true" />}
                        {t('auth.forgot.submit')}
                    </Button>
                </form>

                <div className="text-center text-sm text-muted-foreground">
                    {t('auth.forgot.back_to')} <TextLink href="/login">{t('auth.forgot.login_link')}</TextLink>
                </div>
            </div>
        </AuthLayout>
    );
}
