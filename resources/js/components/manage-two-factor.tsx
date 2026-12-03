import { router, useForm } from '@inertiajs/react';
import { ShieldCheck, ShieldOff } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';

import Heading from '@/components/heading';
import TwoFactorRecoveryCodes from '@/components/two-factor-recovery-codes';
import TwoFactorSetupModal from '@/components/two-factor-setup-modal';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { useTwoFactorAuth } from '@/hooks/use-two-factor-auth';
import { useT } from '@/i18n';
import type { SecurityProps } from '@/types/settings';

export default function ManageTwoFactor({ twoFactor }: { twoFactor: SecurityProps['two_factor'] }) {
    const t = useT();
    const { enabled, setup_pending: setupPending } = twoFactor;
    const {
        setup,
        recoveryCodes,
        setupError,
        recoveryError,
        clearSetupData,
        clearRecoveryCodes,
        clearTwoFactorAuthData,
        fetchSetupData,
        fetchRecoveryCodes,
    } = useTwoFactorAuth();
    const [showSetupModal, setShowSetupModal] = useState(false);
    const [enabling, setEnabling] = useState(false);
    const disableForm = useForm({});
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
                onFinish: () => setEnabling(false),
            },
        );
    }

    function disable() {
        disableForm.delete('/settings/security/two-factor', { preserveScroll: true, preserveState: true });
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

                    <Button variant="destructive" type="button" onClick={disable} disabled={disableForm.processing}>
                        {disableForm.processing ? <Spinner /> : <ShieldOff aria-hidden="true" />}
                        {t('settings.two_factor.disable')}
                    </Button>

                    <TwoFactorRecoveryCodes
                        recoveryCodes={recoveryCodes}
                        fetchRecoveryCodes={fetchRecoveryCodes}
                        clearRecoveryCodes={clearRecoveryCodes}
                        error={recoveryError}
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
