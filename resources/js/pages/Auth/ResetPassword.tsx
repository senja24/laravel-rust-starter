import { useForm } from '@inertiajs/react';
import { KeyRound } from 'lucide-react';
import type { FormEvent } from 'react';

import FormField from '@/components/form-field';
import InputError from '@/components/input-error';
import PasswordInput from '@/components/password-input';
import TextLink from '@/components/text-link';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { useT } from '@/i18n';
import AuthLayout from '@/layouts/auth-layout';
import type { ResetPasswordProps } from '@/types/settings';

export default function AuthResetPassword({ token, email, expired }: ResetPasswordProps) {
    const t = useT();
    const form = useForm({ token, email, password: '', password_confirmation: '' });

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.post('/reset-password', { onFinish: () => form.reset('password', 'password_confirmation') });
    }

    if (expired) {
        return (
            <AuthLayout title={t('auth.reset.title')} description={t('auth.reset.subtitle')}>
                <div className="flex flex-col gap-6 text-center">
                    <InputError message={t('auth.reset.expired')} />
                    <TextLink href="/forgot-password" className="text-sm">
                        {t('auth.reset.request_new')}
                    </TextLink>
                </div>
            </AuthLayout>
        );
    }

    return (
        <AuthLayout title={t('auth.reset.title')} description={t('auth.reset.subtitle')}>
            <form onSubmit={submit} className="grid gap-6">
                <FormField
                    id="email"
                    label={t('auth.field.email')}
                    error={form.errors.email}
                    footer={
                        form.errors.email && (
                            <TextLink href="/forgot-password" className="text-sm">
                                {t('auth.reset.request_new')}
                            </TextLink>
                        )
                    }
                    type="email"
                    autoComplete="username"
                    value={form.data.email}
                    readOnly
                />

                <FormField
                    as={PasswordInput}
                    id="password"
                    label={t('auth.field.password')}
                    hint={t('auth.field.password_hint')}
                    error={form.errors.password}
                    autoComplete="new-password"
                    placeholder={t('auth.field.password')}
                    required
                    autoFocus
                    minLength={8}
                    value={form.data.password}
                    onChange={(event) => form.setData('password', event.target.value)}
                />

                <FormField
                    as={PasswordInput}
                    id="password_confirmation"
                    label={t('auth.field.password_confirmation')}
                    error={form.errors.password_confirmation}
                    autoComplete="new-password"
                    placeholder={t('auth.field.password_confirmation')}
                    required
                    minLength={8}
                    value={form.data.password_confirmation}
                    onChange={(event) => form.setData('password_confirmation', event.target.value)}
                />

                <Button
                    type="submit"
                    className="mt-2 w-full"
                    disabled={form.processing}
                    data-test="reset-password-button"
                >
                    {form.processing ? <Spinner /> : <KeyRound aria-hidden="true" />}
                    {t('auth.reset.submit')}
                </Button>
            </form>
        </AuthLayout>
    );
}
