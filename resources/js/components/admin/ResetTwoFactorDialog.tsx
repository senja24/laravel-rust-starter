import { useForm, usePage } from '@inertiajs/react';
import { ShieldOff } from 'lucide-react';
import { useState, type RefObject } from 'react';

import ConfirmDialog from '@/components/confirm-dialog';
import InputError from '@/components/input-error';
import SecondFactorField from '@/components/second-factor-field';
import { useSecondFactor } from '@/hooks/use-second-factor';
import { tr, useT } from '@/i18n';
import '@/i18n/namespaces/auth';
import '@/i18n/namespaces/settings';
import { pageHeading } from '@/lib/focus';

export type ResetTwoFactorTarget = { id: number; name: string; email: string };

type Errors = Partial<Record<'code' | 'recovery_code' | 'two_factor', string>>;

/**
 * Resets a locked-out user's two-factor and passkeys. Controlled, like `DeleteDialog`, so it can live outside a row's
 * dropdown menu. Only offered to an admin with two-factor, who always confirms with their own code. A stale password
 * confirmation redirects to the confirm-password page, which brings the admin back.
 */
export default function ResetTwoFactorDialog({
    target,
    restoreFocus,
    onClose,
}: {
    target: ResetTwoFactorTarget | null;
    /** The control that opened the dialog, focused again on close while it is still on the page. */
    restoreFocus?: RefObject<HTMLElement | null>;
    onClose: () => void;
}) {
    const t = useT();
    const { locale } = usePage().props;
    const form = useForm({ code: '', recovery_code: '' });
    const secondFactor = useSecondFactor();
    const errors = form.errors as Errors;
    // Kept so the name does not vanish while the dialog animates out.
    const [shown, setShown] = useState<ResetTwoFactorTarget | null>(target);

    if (target !== null && target !== shown) {
        setShown(target);
    }

    function close() {
        secondFactor.reset();
        form.clearErrors();
        onClose();
    }

    function confirm() {
        if (target === null) {
            return;
        }

        form.transform(() => ({ ...secondFactor.value }));
        form.delete(`/admin/users/${target.id}/two-factor`, {
            preserveScroll: true,
            onSuccess: () => close(),
            // The server uses a code up even when the request fails, so every attempt needs a fresh one.
            onFinish: () => secondFactor.clear(),
        });
    }

    return (
        <ConfirmDialog
            open={target !== null}
            onOpenChange={(open) => !open && close()}
            title={t('admin.users.reset_two_factor_title')}
            description={t('admin.users.reset_two_factor_description').replace('{name}', () => shown?.name ?? '')}
            confirmLabel={t('admin.users.reset_two_factor_confirm')}
            cancelLabel={t('admin.actions.cancel')}
            confirmIcon={ShieldOff}
            confirmDisabled={secondFactor.missing}
            processing={form.processing}
            onConfirm={confirm}
            onCloseAutoFocus={(event) => {
                // A row menu unmounts its items, so without a connected trigger the page heading takes focus.
                event.preventDefault();
                const trigger = restoreFocus?.current;

                if (trigger?.isConnected) {
                    trigger.focus();
                } else {
                    pageHeading()?.focus();
                }
            }}
        >
            {shown && <p className="text-sm break-all text-muted-foreground">{shown.email}</p>}
            <InputError message={errors.two_factor && tr(errors.two_factor, locale)} />
            <SecondFactorField
                state={secondFactor}
                id="reset-two-factor"
                error={errors.code ?? errors.recovery_code}
                disabled={form.processing}
                codeHint={t('admin.users.reset_two_factor_code_hint')}
                autoFocus
            />
        </ConfirmDialog>
    );
}
