import { useForm, usePage } from '@inertiajs/react';
import { Save } from 'lucide-react';
import { useRef, type FormEvent } from 'react';

import DeleteUser from '@/components/delete-user';
import Heading from '@/components/heading';
import FormField from '@/components/form-field';
import PasswordInput from '@/components/password-input';
import SecondFactorField from '@/components/second-factor-field';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { useSecondFactor } from '@/hooks/use-second-factor';
import { useT } from '@/i18n';
import { prepareSettingsLayout, settingsLayout } from '@/layouts/settings/settings-shell';
import type { ProfileProps } from '@/types/settings';

export default function SettingsProfile({ two_factor_enabled: twoFactorEnabled }: ProfileProps) {
    const t = useT();
    const { auth } = usePage().props;
    const user = auth.user;
    const currentPasswordInput = useRef<HTMLInputElement>(null);
    const form = useForm({ name: user?.name ?? '', email: user?.email ?? '', current_password: '' });
    const emailChanged = form.data.email !== user?.email;
    const showCurrentPassword = emailChanged || Boolean(form.errors.current_password);
    // A new address takes over password resets, so with two-factor on it also needs the second factor.
    const secondFactor = useSecondFactor();
    const secondFactorErrors = form.errors as Partial<Record<'code' | 'recovery_code', string>>;
    // Also shown on a code error, which a page loaded before two-factor was enabled would otherwise have nowhere to put.
    const needsSecondFactor =
        emailChanged && (twoFactorEnabled || Boolean(secondFactorErrors.code ?? secondFactorErrors.recovery_code));

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.transform((data) => {
            const { current_password: currentPassword, ...rest } = data;

            if (data.email === user?.email) {
                return rest;
            }

            return needsSecondFactor
                ? { ...rest, current_password: currentPassword, ...secondFactor.value }
                : { ...rest, current_password: currentPassword };
        });
        form.patch('/settings/profile', {
            preserveScroll: true,
            onError: (errors) => {
                if (errors.current_password) {
                    currentPasswordInput.current?.focus();
                }
            },
            onFinish: () => {
                form.reset('current_password');
                // The server uses a code up even when the change fails, so every attempt needs a fresh one.
                secondFactor.clear();
            },
        });
    }

    return (
        <>
            <div className="space-y-6">
                <Heading
                    variant="small"
                    title={t('settings.profile.title')}
                    description={t('settings.profile.description')}
                />

                <form onSubmit={submit} className="space-y-6">
                    <FormField
                        id="name"
                        label={t('auth.field.name')}
                        error={form.errors.name}
                        className="mt-1 block w-full"
                        autoComplete="name"
                        placeholder={t('auth.field.name')}
                        required
                        maxLength={255}
                        value={form.data.name}
                        onChange={(event) => form.setData('name', event.target.value)}
                    />

                    <FormField
                        id="email"
                        label={t('auth.field.email')}
                        error={form.errors.email}
                        className="mt-1 block w-full"
                        type="email"
                        autoComplete="username"
                        placeholder="email@example.com"
                        required
                        maxLength={255}
                        value={form.data.email}
                        onChange={(event) => form.setData('email', event.target.value)}
                    />

                    {showCurrentPassword && (
                        <FormField
                            as={PasswordInput}
                            id="current_password"
                            label={t('settings.profile.current_password')}
                            hint={t('settings.profile.current_password_hint')}
                            error={form.errors.current_password}
                            className="mt-1 block w-full"
                            ref={currentPasswordInput}
                            autoComplete="current-password"
                            placeholder={t('settings.profile.current_password')}
                            required={emailChanged}
                            value={form.data.current_password}
                            onChange={(event) => form.setData('current_password', event.target.value)}
                        />
                    )}

                    {needsSecondFactor && (
                        <SecondFactorField
                            state={secondFactor}
                            id="profile"
                            error={secondFactorErrors.code ?? secondFactorErrors.recovery_code}
                            disabled={form.processing}
                            codeHint={t('settings.profile.code_hint')}
                        />
                    )}

                    <div className="flex items-center gap-4">
                        <Button
                            type="submit"
                            disabled={form.processing || (needsSecondFactor && secondFactor.missing)}
                            data-test="update-profile-button"
                        >
                            {form.processing ? <Spinner /> : <Save aria-hidden="true" />}
                            {t('settings.profile.save')}
                        </Button>
                    </div>
                </form>
            </div>

            <DeleteUser />
        </>
    );
}

SettingsProfile.layout = settingsLayout('settings.profile.page_title', '/settings/profile');
SettingsProfile.prepare = prepareSettingsLayout;
