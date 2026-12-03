import { useForm } from '@inertiajs/react';
import { Save } from 'lucide-react';
import { useRef, type FormEvent } from 'react';

import Heading from '@/components/heading';
import FormField from '@/components/form-field';
import ManagePasskeys from '@/components/manage-passkeys';
import ManageTwoFactor from '@/components/manage-two-factor';
import PasswordInput from '@/components/password-input';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import '@/i18n/namespaces/passkeys';
import { useT } from '@/i18n';
import { prepareSettingsLayout, settingsLayout } from '@/layouts/settings/settings-shell';
import type { SecurityProps } from '@/types/settings';

export default function SettingsSecurity({ two_factor: twoFactor, passkeys }: SecurityProps) {
    const t = useT();
    const passwordInput = useRef<HTMLInputElement>(null);
    const currentPasswordInput = useRef<HTMLInputElement>(null);
    const form = useForm({ current_password: '', password: '', password_confirmation: '' });

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.put('/settings/password', {
            preserveScroll: true,
            onSuccess: () => form.reset(),
            onError: (errors) => {
                if (errors.password) {
                    form.reset('password', 'password_confirmation');
                    passwordInput.current?.focus();
                }

                if (errors.current_password) {
                    form.reset('current_password');
                    currentPasswordInput.current?.focus();
                }
            },
        });
    }

    return (
        <>
            <div className="space-y-6">
                <Heading
                    variant="small"
                    title={t('settings.password.title')}
                    description={t('settings.password.description')}
                />

                <form onSubmit={submit} className="space-y-6">
                    <FormField
                        as={PasswordInput}
                        id="current_password"
                        label={t('settings.password.current')}
                        error={form.errors.current_password}
                        className="mt-1 block w-full"
                        ref={currentPasswordInput}
                        autoComplete="current-password"
                        placeholder={t('settings.password.current')}
                        required
                        value={form.data.current_password}
                        onChange={(event) => form.setData('current_password', event.target.value)}
                    />

                    <FormField
                        as={PasswordInput}
                        id="password"
                        label={t('settings.password.new')}
                        hint={t('auth.field.password_hint')}
                        error={form.errors.password}
                        className="mt-1 block w-full"
                        ref={passwordInput}
                        autoComplete="new-password"
                        placeholder={t('settings.password.new')}
                        required
                        minLength={8}
                        value={form.data.password}
                        onChange={(event) => form.setData('password', event.target.value)}
                    />

                    <FormField
                        as={PasswordInput}
                        id="password_confirmation"
                        label={t('settings.password.confirm')}
                        error={form.errors.password_confirmation}
                        className="mt-1 block w-full"
                        autoComplete="new-password"
                        placeholder={t('settings.password.confirm')}
                        required
                        minLength={8}
                        value={form.data.password_confirmation}
                        onChange={(event) => form.setData('password_confirmation', event.target.value)}
                    />

                    <div className="flex items-center gap-4">
                        <Button type="submit" disabled={form.processing} data-test="update-password-button">
                            {form.processing ? <Spinner /> : <Save aria-hidden="true" />}
                            {t('settings.password.save')}
                        </Button>
                    </div>
                </form>
            </div>

            <ManageTwoFactor twoFactor={twoFactor} />

            <ManagePasskeys passkeys={passkeys} twoFactorEnabled={twoFactor.enabled} />
        </>
    );
}

SettingsSecurity.layout = settingsLayout('settings.security.page_title', '/settings/security');
SettingsSecurity.prepare = prepareSettingsLayout;
