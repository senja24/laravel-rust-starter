import { useForm } from '@inertiajs/react';
import { Eye, EyeOff, LockKeyhole, RefreshCw } from 'lucide-react';
import { useState } from 'react';

import InputError from '@/components/input-error';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Spinner } from '@/components/ui/spinner';
import { useT, type TKey } from '@/i18n';
import type { RecoveryCodes } from '@/types/settings';

export default function TwoFactorRecoveryCodes({
    recoveryCodes,
    fetchRecoveryCodes,
    clearRecoveryCodes,
    error,
}: {
    recoveryCodes: RecoveryCodes;
    fetchRecoveryCodes: () => Promise<void>;
    clearRecoveryCodes: () => void;
    error: TKey | null;
}) {
    const t = useT();
    const [visible, setVisible] = useState(false);
    const [loading, setLoading] = useState(false);
    const form = useForm({});

    async function toggleVisibility() {
        if (!visible && recoveryCodes.length === 0) {
            setLoading(true);
            await fetchRecoveryCodes();
            setLoading(false);
        }

        if (visible) {
            clearRecoveryCodes();
        }

        setVisible(!visible);
    }

    function regenerate() {
        form.post('/settings/security/two-factor/recovery-codes', {
            preserveScroll: true,
            preserveState: true,
            onSuccess: () => {
                clearRecoveryCodes();
                void fetchRecoveryCodes();
            },
        });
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
                        onClick={() => void toggleVisibility()}
                        disabled={loading}
                        className="w-fit"
                        aria-expanded={visible}
                        aria-controls="recovery-codes-section"
                    >
                        <VisibilityIcon className="size-4" aria-hidden="true" />
                        {visible ? t('settings.recovery.hide') : t('settings.recovery.view')}
                    </Button>

                    {visible && !error && (
                        <Button
                            type="button"
                            variant="secondary"
                            onClick={regenerate}
                            disabled={form.processing}
                            aria-describedby="regenerate-warning"
                        >
                            {form.processing ? <Spinner /> : <RefreshCw />}
                            {t('settings.recovery.regenerate')}
                        </Button>
                    )}
                </div>

                <div id="recovery-codes-section" className={visible ? 'mt-3 flex flex-col gap-3' : undefined}>
                    {visible &&
                        (error ? (
                            <InputError message={t(error)} />
                        ) : (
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
                        ))}
                </div>
            </CardContent>
        </Card>
    );
}
