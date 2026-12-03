import { router, useForm, usePage } from '@inertiajs/react';
import { ShieldCheck, ShieldOff } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';

import ConfirmDialog from '@/components/confirm-dialog';
import Heading from '@/components/heading';
import SecondFactorField from '@/components/second-factor-field';
import TwoFactorRecoveryCodes from '@/components/two-factor-recovery-codes';
import TwoFactorSetupModal from '@/components/two-factor-setup-modal';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { useSecondFactor } from '@/hooks/use-second-factor';
import { useTwoFactorAuth } from '@/hooks/use-two-factor-auth';
import { tr, useT } from '@/i18n';
import { toast } from '@/lib/toast';
import type { SecurityProps } from '@/types/settings';

export default function ManageTwoFactor({ twoFactor }: { twoFactor: SecurityProps['two_factor'] }) {
    const t = useT();
    const { locale } = usePage().props;
    const { enabled, setup_pending: setupPending } = twoFactor;
    const {
        setup,
        recoveryCodes,
        setupError,
        clearSetupData,
        clearRecoveryCodes,
        clearTwoFactorAuthData,
        fetchSetupData,
        fetchRecoveryCodes,
        regenerateRecoveryCodes,
    } = useTwoFactorAuth();
    const [showSetupModal, setShowSetupModal] = useState(false);
    const [enabling, setEnabling] = useState(false);
    const disableForm = useForm({ code: '', recovery_code: '' });
    const disableFactor = useSecondFactor();
    const [showDisableDialog, setShowDisableDialog] = useState(false);
    const previouslyEnabled = useRef(enabled);

    useEffect(() => {
        if (previouslyEnabled.current && !enabled) {
            clearTwoFactorAuthData();
        }

        previouslyEnabled.current = enabled;
    }, [enabled, clearTwoFactorAuthData]);

    function enable() {
        router.post(
            '/settings/security/two-factor',
            {},
            {
                preserveScroll: true,
                preserveState: true,
                onStart: () => setEnabling(true),
                onSuccess: () => setShowSetupModal(true),
                // Refused while an email change can still be undone; the page has no field for it.
                onError: (errors) => {
                    const message = Object.values(errors)[0];

                    if (message) {
                        toast.error(tr(message, locale));
                    }
                },
                onFinish: () => setEnabling(false),
            },
        );
    }

    function openDisableDialog(open: boolean) {
        if (open) {
            disableFactor.reset();
            disableForm.clearErrors();
        }

        setShowDisableDialog(open);
    }

    function disable() {
        // The server expects exactly one of code / recovery_code, in the body.
        disableForm.transform(() => ({ ...disableFactor.value }));
        disableForm.delete('/settings/security/two-factor', {
            preserveScroll: true,
            preserveState: true,
            onSuccess: () => setShowDisableDialog(false),
            // The server uses a code up even when the request fails, so every attempt needs a fresh one.
            onFinish: () => disableFactor.clear(),
        });
    }

    return (
        <div className="space-y-6">
            <Heading
                variant="small"
                title={t('settings.two_factor.title')}
                description={t('settings.two_factor.description')}
            />
            {enabled ? (
                <div className="flex flex-col items-start gap-4">
                    <p className="text-sm text-muted-foreground">{t('settings.two_factor.enabled_text')}</p>

                    <ConfirmDialog
                        open={showDisableDialog}
                        onOpenChange={openDisableDialog}
                        trigger={
                            <Button variant="destructive" type="button">
                                <ShieldOff aria-hidden="true" />
                                {t('settings.two_factor.disable')}
                            </Button>
                        }
                        title={t('settings.two_factor.disable_title')}
                        description={t('settings.two_factor.disable_description')}
                        confirmLabel={t('settings.two_factor.disable')}
                        cancelLabel={t('settings.second_factor.cancel')}
                        confirmIcon={ShieldOff}
                        confirmDisabled={disableFactor.missing}
                        processing={disableForm.processing}
                        onConfirm={disable}
                    >
                        <SecondFactorField
                            state={disableFactor}
                            id="disable-two-factor"
                            error={disableForm.errors.code ?? disableForm.errors.recovery_code}
                            disabled={disableForm.processing}
                            autoFocus
                        />
                    </ConfirmDialog>

                    <TwoFactorRecoveryCodes
                        recoveryCodes={recoveryCodes}
                        fetchRecoveryCodes={fetchRecoveryCodes}
                        regenerateRecoveryCodes={regenerateRecoveryCodes}
                        clearRecoveryCodes={clearRecoveryCodes}
                    />
                </div>
            ) : (
                <div className="flex flex-col items-start gap-4">
                    <p className="text-sm text-muted-foreground">{t('settings.two_factor.disabled_text')}</p>

                    {setupPending ? (
                        <Button type="button" onClick={() => setShowSetupModal(true)}>
                            <ShieldCheck aria-hidden="true" />
                            {t('settings.two_factor.continue_setup')}
                        </Button>
                    ) : (
                        <Button type="button" onClick={enable} disabled={enabling}>
                            {enabling ? <Spinner /> : <ShieldCheck aria-hidden="true" />}
                            {t('settings.two_factor.enable')}
                        </Button>
                    )}
                </div>
            )}

            <TwoFactorSetupModal
                isOpen={showSetupModal}
                onClose={() => setShowSetupModal(false)}
                setup={setup}
                error={setupError}
                clearSetupData={clearSetupData}
                fetchSetupData={fetchSetupData}
            />
        </div>
    );
}
