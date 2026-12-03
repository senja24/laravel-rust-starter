import { useForm, usePage } from '@inertiajs/react';
import { Save } from 'lucide-react';
import { useRef, type FormEvent } from 'react';

import DeleteUser from '@/components/delete-user';
import Heading from '@/components/heading';
import FormField from '@/components/form-field';
import PasswordInput from '@/components/password-input';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { useT } from '@/i18n';
import SettingsShell from '@/layouts/settings/settings-shell';

export default function SettingsProfile() {
    const t = useT();
    const { auth } = usePage().props;
    const user = auth.user;
    const currentPasswordInput = useRef<HTMLInputElement>(null);
    const form = useForm({ name: user?.name ?? '', email: user?.email ?? '', current_password: '' });
    const emailChanged = form.data.email !== user?.email;
    const showCurrentPassword = emailChanged || Boolean(form.errors.current_password);

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.transform((data) => {
            const { current_password: currentPassword, ...rest } = data;

            return data.email === user?.email ? rest : { ...rest, current_password: currentPassword };
        });
        form.patch('/settings/profile', {
            preserveScroll: true,
            onError: (errors) => {
                if (errors.current_password) {
                    currentPasswordInput.current?.focus();
                }
            },
            onFinish: () => form.reset('current_password'),
        });
    }

    return (
        <SettingsShell title={t('settings.profile.page_title')}>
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

                    <div className="flex items-center gap-4">
                        <Button type="submit" disabled={form.processing} data-test="update-profile-button">
                            {form.processing ? <Spinner /> : <Save aria-hidden="true" />}
                            {t('settings.profile.save')}
                        </Button>
                    </div>
                </form>
            </div>

            <DeleteUser />
        </SettingsShell>
    );
}
