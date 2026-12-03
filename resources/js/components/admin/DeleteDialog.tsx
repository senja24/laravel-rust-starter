import { router } from '@inertiajs/react';
import { useRef, useState } from 'react';

import ConfirmDialog from '@/components/confirm-dialog';
import { useT } from '@/i18n';
import { pageHeading } from '@/lib/focus';

export type DeleteTarget = { url: string; name: string };

/** Controlled so it can live outside a row's dropdown menu, which unmounts its items when it closes. */
export default function DeleteDialog({ target, onClose }: { target: DeleteTarget | null; onClose: () => void }) {
    const t = useT();
    const [processing, setProcessing] = useState(false);
    // Kept so the name does not vanish while the dialog animates out.
    const [shown, setShown] = useState<DeleteTarget | null>(target);
    const deleted = useRef(false);

    if (target !== null && target !== shown) {
        setShown(target);
    }

    function confirm() {
        if (target === null || processing) {
            return;
        }

        setProcessing(true);
        router.delete(target.url, {
            preserveScroll: true,
            onSuccess: () => {
                deleted.current = true;
            },
            onFinish: () => {
                setProcessing(false);
                onClose();
            },
        });
    }

    return (
        <ConfirmDialog
            open={target !== null}
            onOpenChange={(open) => !open && onClose()}
            title={t('admin.delete.title')}
            description={
                shown === null
                    ? t('admin.delete.description')
                    : t('admin.delete.description_named').replace('{name}', () => shown.name)
            }
            confirmLabel={t('admin.delete.confirm')}
            cancelLabel={t('admin.actions.cancel')}
            processing={processing}
            onConfirm={confirm}
            onCloseAutoFocus={(event) => {
                // There is no trigger to return to (the row menu unmounts), and after a delete the row is gone too.
                deleted.current = false;
                event.preventDefault();
                pageHeading()?.focus();
            }}
        />
    );
}
