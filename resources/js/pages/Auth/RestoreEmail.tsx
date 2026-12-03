import { useForm, usePage } from '@inertiajs/react';
import { Undo2 } from 'lucide-react';
import type { FormEvent } from 'react';

import TextLink from '@/components/text-link';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { useT } from '@/i18n';
import { authLayout } from '@/layouts/auth-layout';
import type { RestoreEmailProps } from '@/types/settings';

/** The "this wasn't me" link from an email-change notice: it asks first, so opening the link changes nothing. */
export default function AuthRestoreEmail({ valid }: RestoreEmailProps) {
    const t = useT();
    // The token in this URL is the only proof the request is allowed.
    const { url } = usePage();
    const form = useForm({});

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.post(url);
    }

    if (!valid) {
        return (
            <>
                <TextLink href="/login" className="text-center text-sm">
                    {t('auth.restore_email.back')}
                </TextLink>
            </>
        );
    }

    return (
        <>
            <form onSubmit={submit} className="flex flex-col gap-6">
                <Button type="submit" className="w-full" disabled={form.processing} data-test="restore-email-button">
                    {form.processing ? <Spinner /> : <Undo2 aria-hidden="true" />}
                    {t('auth.restore_email.submit')}
                </Button>
            </form>
        </>
    );
}

AuthRestoreEmail.layout = ({ valid }: RestoreEmailProps) =>
    authLayout('auth.restore_email.title', valid ? 'auth.restore_email.description' : 'error.email_restore_invalid');
