import { useForm } from '@inertiajs/react';
import { LogIn } from 'lucide-react';
import type { FormEvent } from 'react';

import FormField, { Field } from '@/components/form-field';
import PasskeyVerify from '@/components/passkey-verify';
import PasswordInput from '@/components/password-input';
import StatusMessage from '@/components/status-message';
import TextLink from '@/components/text-link';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Spinner } from '@/components/ui/spinner';
import { useT } from '@/i18n';
import AuthLayout from '@/layouts/auth-layout';

export default function AuthLogin() {
    const t = useT();
    const form = useForm({ email: '', password: '', remember: false });

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.post('/login', { onFinish: () => form.reset('password') });
    }

    return (
        <AuthLayout title={t('auth.login.title')} description={t('auth.login.subtitle')}>
            <StatusMessage />
            <PasskeyVerify />
            <form onSubmit={submit} className="flex flex-col gap-6">
                <div className="grid gap-6">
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

                    <FormField
                        as={PasswordInput}
                        id="password"
                        label={t('auth.field.password')}
                        labelExtra={
                            <TextLink href="/forgot-password" className="ml-auto text-sm">
                                {t('auth.login.forgot')}
                            </TextLink>
                        }
                        error={form.errors.password}
                        autoComplete="current-password"
                        placeholder={t('auth.field.password')}
                        required
                        value={form.data.password}
                        onChange={(event) => form.setData('password', event.target.value)}
                    />

                    <Field id="remember" variant="checkbox" label={t('auth.field.remember')}>
                        {(control) => (
                            <Checkbox
                                {...control}
                                checked={form.data.remember}
                                onCheckedChange={(checked) => form.setData('remember', checked === true)}
                            />
                        )}
                    </Field>

                    <Button type="submit" className="mt-4 w-full" disabled={form.processing} data-test="login-button">
                        {form.processing ? <Spinner /> : <LogIn aria-hidden="true" />}
                        {t('auth.login.submit')}
                    </Button>
                </div>

                <div className="text-center text-sm text-muted-foreground">
                    {t('auth.login.no_account')} <TextLink href="/register">{t('auth.login.register_link')}</TextLink>
                </div>
            </form>
        </AuthLayout>
    );
}
