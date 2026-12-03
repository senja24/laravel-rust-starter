import { Eye, EyeOff, LockKeyhole, RefreshCw } from 'lucide-react';
import { useState } from 'react';
import { toast } from '@/lib/toast';

import ConfirmDialog from '@/components/confirm-dialog';
import SecondFactorField from '@/components/second-factor-field';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { useSecondFactor } from '@/hooks/use-second-factor';
import type { RecoveryCodesResult } from '@/hooks/use-two-factor-auth';
import { useT } from '@/i18n';
import type { RecoveryCodes, SecondFactor } from '@/types/settings';

type Mode = 'view' | 'regenerate';

export default function TwoFactorRecoveryCodes({
    recoveryCodes,
    fetchRecoveryCodes,
    regenerateRecoveryCodes,
    clearRecoveryCodes,
}: {
    recoveryCodes: RecoveryCodes;
    fetchRecoveryCodes: (secondFactor: SecondFactor) => Promise<RecoveryCodesResult>;
    regenerateRecoveryCodes: (secondFactor: SecondFactor) => Promise<RecoveryCodesResult>;
    clearRecoveryCodes: () => void;
}) {
    const t = useT();
    const [visible, setVisible] = useState(false);
    const [mode, setMode] = useState<Mode>('view');
    const [dialogOpen, setDialogOpen] = useState(false);
    const [processing, setProcessing] = useState(false);
    const [codeError, setCodeError] = useState<string | null>(null);
    const secondFactor = useSecondFactor();

    function openDialog(next: Mode) {
        secondFactor.reset();
        setCodeError(null);
        setMode(next);
        setDialogOpen(true);
    }

    function toggleVisibility() {
        if (visible) {
            clearRecoveryCodes();
            setVisible(false);
        } else {
            openDialog('view');
        }
    }

    async function confirm() {
        setProcessing(true);
        const result = await (mode === 'view' ? fetchRecoveryCodes : regenerateRecoveryCodes)(secondFactor.value);
        setProcessing(false);
        // The server uses a code up even when the request fails, so every attempt needs a fresh one.
        secondFactor.clear();

        if (result.ok) {
            setDialogOpen(false);
            setVisible(true);

            if (mode === 'regenerate') {
                toast(t('toast.recovery_codes_regenerated'));
            }
        } else {
            setCodeError(result.codeError);
        }
    }

    const VisibilityIcon = visible ? EyeOff : Eye;

    return (
        <Card>
            <CardHeader>
                <CardTitle className="flex gap-3">
                    <LockKeyhole className="size-4" aria-hidden="true" />
                    <h3>{t('settings.recovery.title')}</h3>
                </CardTitle>
                <CardDescription>{t('settings.recovery.description')}</CardDescription>
            </CardHeader>
            <CardContent>
                <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                    <Button
                        type="button"
                        onClick={toggleVisibility}
                        className="w-fit"
                        aria-expanded={visible}
                        aria-controls="recovery-codes-section"
                    >
                        <VisibilityIcon className="size-4" aria-hidden="true" />
                        {visible ? t('settings.recovery.hide') : t('settings.recovery.view')}
                    </Button>

                    {visible && (
                        <Button
                            type="button"
                            variant="secondary"
                            onClick={() => openDialog('regenerate')}
                            aria-describedby="regenerate-warning"
                        >
                            <RefreshCw />
                            {t('settings.recovery.regenerate')}
                        </Button>
                    )}
                </div>

                <div id="recovery-codes-section" className={visible ? 'mt-3 flex flex-col gap-3' : undefined}>
                    {visible && (
                        <>
                            <ul
                                aria-label={t('settings.recovery.list_label')}
                                className="grid gap-1 rounded-lg bg-muted p-4 font-mono text-sm"
                            >
                                {recoveryCodes.map((code) => (
                                    <li key={code} className="select-text">
                                        {code}
                                    </li>
                                ))}
                            </ul>
                            <p id="regenerate-warning" className="text-xs text-muted-foreground">
                                {t('settings.recovery.warning')}
                            </p>
                        </>
                    )}
                </div>

                <ConfirmDialog
                    open={dialogOpen}
                    onOpenChange={setDialogOpen}
                    title={
                        mode === 'view' ? t('settings.recovery.view_title') : t('settings.recovery.regenerate_title')
                    }
                    description={
                        mode === 'view'
                            ? t('settings.recovery.view_description')
                            : t('settings.recovery.regenerate_description')
                    }
                    confirmLabel={mode === 'view' ? t('settings.recovery.show') : t('settings.recovery.regenerate')}
                    cancelLabel={t('settings.second_factor.cancel')}
                    confirmIcon={mode === 'view' ? Eye : RefreshCw}
                    confirmVariant={mode === 'view' ? 'default' : 'destructive'}
                    confirmDisabled={secondFactor.missing}
                    processing={processing}
                    onConfirm={() => void confirm()}
                >
                    <SecondFactorField
                        state={secondFactor}
                        id="recovery-codes"
                        error={codeError ?? undefined}
                        disabled={processing}
                        autoFocus
                    />
                </ConfirmDialog>
            </CardContent>
        </Card>
    );
}
