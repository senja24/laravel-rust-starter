import { useForm } from '@inertiajs/react';
import { Trash2 } from 'lucide-react';
import { useRef, useState } from 'react';

import ConfirmDialog from '@/components/confirm-dialog';
import Heading from '@/components/heading';
import FormField from '@/components/form-field';
import PasswordInput from '@/components/password-input';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { useT } from '@/i18n';

export default function DeleteUser() {
    const t = useT();
    const [open, setOpen] = useState(false);
    const passwordInput = useRef<HTMLInputElement>(null);
    const form = useForm({ password: '' });

    function submit() {
        form.delete('/settings/profile', {
            preserveScroll: true,
            onSuccess: () => setOpen(false),
            onError: () => passwordInput.current?.focus(),
            onFinish: () => form.reset('password'),
        });
    }

    function handleOpenChange(next: boolean) {
        setOpen(next);

        if (!next) {
            form.reset();
            form.clearErrors();
        }
    }

    return (
        <div className="space-y-6">
            <Heading
                variant="small"
                title={t('settings.delete.title')}
                description={t('settings.delete.description')}
            />
            <Card className="bg-red-50 ring-red-100 dark:bg-red-700/10 dark:ring-red-200/10">
                <CardContent className="space-y-4">
                    <div className="space-y-0.5 text-red-600 dark:text-red-100">
                        <p className="font-medium">{t('settings.delete.warning_title')}</p>
                        <p className="text-sm">{t('settings.delete.warning_body')}</p>
                    </div>

                    <ConfirmDialog
                        open={open}
                        onOpenChange={handleOpenChange}
                        trigger={
                            <Button variant="destructive" data-test="delete-user-button">
                                <Trash2 aria-hidden="true" />
                                {t('settings.delete.button')}
                            </Button>
                        }
                        title={t('settings.delete.dialog_title')}
                        description={t('settings.delete.dialog_description')}
                        confirmLabel={t('settings.delete.button')}
                        cancelLabel={t('settings.delete.cancel')}
                        processing={form.processing}
                        onConfirm={submit}
                        confirmTestId="confirm-delete-user-button"
                    >
                        <FormField
                            as={PasswordInput}
                            name="password"
                            label={t('settings.delete.password')}
                            labelClassName="sr-only"
                            error={form.errors.password}
                            ref={passwordInput}
                            placeholder={t('settings.delete.password')}
                            autoComplete="current-password"
                            required
                            value={form.data.password}
                            onChange={(event) => form.setData('password', event.target.value)}
                        />
                    </ConfirmDialog>
                </CardContent>
            </Card>
        </div>
    );
}
