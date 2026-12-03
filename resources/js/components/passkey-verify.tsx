import { usePage } from '@inertiajs/react';
import { KeyRound } from 'lucide-react';

import InputError from '@/components/input-error';
import { Button } from '@/components/ui/button';
import { Separator } from '@/components/ui/separator';
import { Spinner } from '@/components/ui/spinner';
import { usePasskeyVerify } from '@/hooks/use-passkey-verify';
import { tr, useT } from '@/i18n';

export default function PasskeyVerify() {
    const t = useT();
    const { locale } = usePage().props;
    const { verify, isLoading, error, cancelled, isSupported } = usePasskeyVerify();

    if (!isSupported) {
        return null;
    }

    return (
        <>
            <div className="grid gap-2">
                <Button
                    type="button"
                    variant="outline"
                    className="w-full"
                    onClick={() => void verify()}
                    disabled={isLoading}
                    data-test="passkey-login-button"
                >
                    {isLoading ? <Spinner /> : <KeyRound className="size-4" aria-hidden="true" />}
                    {isLoading ? t('passkeys.signing_in') : t('passkeys.sign_in')}
                </Button>
                <InputError message={error ? tr(error, locale) : undefined} className="text-center" />
                <div role="status" className="text-center text-sm text-muted-foreground">
                    {cancelled ? t('passkeys.cancelled') : null}
                </div>
            </div>

            <div className="relative" aria-hidden="true">
                <div className="absolute inset-0 flex items-center">
                    <Separator className="w-full" />
                </div>
                <div className="relative flex justify-center text-xs uppercase">
                    <span className="bg-background px-2 text-muted-foreground">{t('passkeys.separator')}</span>
                </div>
            </div>
        </>
    );
}
