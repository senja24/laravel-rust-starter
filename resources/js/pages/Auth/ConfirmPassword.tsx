import { useForm } from '@inertiajs/react';
import { ShieldCheck } from 'lucide-react';
import type { FormEvent } from 'react';

import FormField from '@/components/form-field';
import PasswordInput from '@/components/password-input';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { useT } from '@/i18n';
import { authLayout } from '@/layouts/auth-layout';

export default function AuthConfirmPassword() {
    const t = useT();
    const form = useForm({ password: '' });

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.post('/confirm-password', { onFinish: () => form.reset('password') });
    }

    return (
        <>
            <form onSubmit={submit} className="flex flex-col gap-6">
                <FormField
                    as={PasswordInput}
                    id="password"
                    label={t('auth.field.password')}
                    error={form.errors.password}
                    autoComplete="current-password"
                    placeholder={t('auth.field.password')}
                    required
                    autoFocus
                    value={form.data.password}
                    onChange={(event) => form.setData('password', event.target.value)}
                />

                <Button type="submit" className="w-full" disabled={form.processing} data-test="confirm-password-button">
                    {form.processing ? <Spinner /> : <ShieldCheck aria-hidden="true" />}
                    {t('auth.confirm.submit')}
                </Button>
            </form>
        </>
    );
}

AuthConfirmPassword.layout = authLayout('auth.confirm.title', 'auth.confirm.subtitle');
