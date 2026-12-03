import { router, usePage } from '@inertiajs/react';
import { useRef, useState } from 'react';

import ConfirmDialog from '@/components/confirm-dialog';
import InputError from '@/components/input-error';
import SecondFactorField from '@/components/second-factor-field';
import { useSecondFactor } from '@/hooks/use-second-factor';
import { tr, useT } from '@/i18n';
import '@/i18n/namespaces/auth';
import '@/i18n/namespaces/settings';
import { pageHeading } from '@/lib/focus';

/** `secondFactor` asks for the acting admin's own code, which deleting an admin needs. */
export type DeleteTarget = { url: string; name: string; secondFactor?: boolean };

/**
 * Controlled so it can live outside a row's dropdown menu, which unmounts its items when it closes. A stale password
 * confirmation redirects to the confirm-password page, which brings the user back; a refusal keeps the dialog open
 * with its error.
 */
export default function DeleteDialog({ target, onClose }: { target: DeleteTarget | null; onClose: () => void }) {
    const t = useT();
    const { locale } = usePage().props;
    const [processing, setProcessing] = useState(false);
    const [error, setError] = useState<string | null>(null);
    const secondFactor = useSecondFactor();
    // Kept so the name does not vanish while the dialog animates out.
    const [shown, setShown] = useState<DeleteTarget | null>(target);
    const deleted = useRef(false);

    if (target !== null && target !== shown) {
        setShown(target);
    }

    function close() {
        secondFactor.reset();
        setError(null);
        onClose();
    }

    function confirm() {
        if (target === null || processing) {
            return;
        }

        setProcessing(true);
        setError(null);
        router.delete(target.url, {
            data: target.secondFactor ? { ...secondFactor.value } : {},
            preserveScroll: true,
            onSuccess: () => {
                deleted.current = true;
                close();
            },
            onError: (errors) => setError(Object.values(errors)[0] ?? null),
            onFinish: () => {
                setProcessing(false);
                // The server uses a code up even when the request fails, so every attempt needs a fresh one.
                secondFactor.clear();
            },
        });
    }

    return (
        <ConfirmDialog
            open={target !== null}
            onOpenChange={(open) => !open && close()}
            title={t('admin.delete.title')}
            description={
                shown === null
                    ? t('admin.delete.description')
                    : t('admin.delete.description_named').replace('{name}', () => shown.name)
            }
            confirmLabel={t('admin.delete.confirm')}
            cancelLabel={t('admin.actions.cancel')}
            confirmDisabled={Boolean(shown?.secondFactor) && secondFactor.missing}
            processing={processing}
            onConfirm={confirm}
            onCloseAutoFocus={(event) => {
                // There is no trigger to return to (the row menu unmounts), and after a delete the row is gone too.
                deleted.current = false;
                event.preventDefault();
                pageHeading()?.focus();
            }}
        >
            {shown?.secondFactor && (
                <SecondFactorField
                    state={secondFactor}
                    id="delete-second-factor"
                    error={error ?? undefined}
                    disabled={processing}
                    codeHint={t('admin.users.delete_admin_code_hint')}
                    autoFocus
                />
            )}
            {!shown?.secondFactor && <InputError message={error ? tr(error, locale) : undefined} />}
        </ConfirmDialog>
    );
}
