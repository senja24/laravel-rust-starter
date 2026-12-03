import { useForm } from '@inertiajs/react';
import { UserPlus } from 'lucide-react';
import type { FormEvent } from 'react';

import FormField from '@/components/form-field';
import PasswordInput from '@/components/password-input';
import TextLink from '@/components/text-link';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { useT } from '@/i18n';
import AuthLayout from '@/layouts/auth-layout';

export default function AuthRegister() {
    const t = useT();
    const form = useForm({ name: '', email: '', password: '', password_confirmation: '' });

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.post('/register', { onFinish: () => form.reset('password', 'password_confirmation') });
    }

    return (
        <AuthLayout title={t('auth.register.title')} description={t('auth.register.subtitle')}>
            <form onSubmit={submit} className="flex flex-col gap-6">
                <div className="grid gap-6">
                    <FormField
                        id="name"
                        label={t('auth.field.name')}
                        error={form.errors.name}
                        autoComplete="name"
                        placeholder={t('auth.field.name')}
                        required
                        autoFocus
                        maxLength={255}
                        value={form.data.name}
                        onChange={(event) => form.setData('name', event.target.value)}
                    />

                    <FormField
                        id="email"
                        label={t('auth.field.email')}
                        error={form.errors.email}
                        type="email"
                        autoComplete="email"
                        placeholder="email@example.com"
                        required
                        maxLength={255}
                        value={form.data.email}
                        onChange={(event) => form.setData('email', event.target.value)}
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
                        data-test="register-user-button"
                    >
                        {form.processing ? <Spinner /> : <UserPlus aria-hidden="true" />}
                        {t('auth.register.submit')}
                    </Button>
                </div>

                <div className="text-center text-sm text-muted-foreground">
                    {t('auth.register.has_account')} <TextLink href="/login">{t('auth.register.login_link')}</TextLink>
                </div>
            </form>
        </AuthLayout>
    );
}
