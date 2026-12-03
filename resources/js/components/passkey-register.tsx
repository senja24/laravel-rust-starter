import { usePage } from '@inertiajs/react';
import { Fingerprint, KeyRound, X } from 'lucide-react';
import { useEffect, useRef, useState, type FormEvent } from 'react';

import FormField from '@/components/form-field';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { Spinner } from '@/components/ui/spinner';
import { usePasskeyRegister } from '@/hooks/use-passkey-register';
import { useT } from '@/i18n';

const NAME_MAX = 100;

function suggestedName(): string {
    const ua = navigator.userAgent;
    const browser = [
        { pattern: /Edg|Edge/, name: 'Edge' },
        { pattern: /OPR|Opera|OPiOS/, name: 'Opera' },
        { pattern: /Firefox|FxiOS/, name: 'Firefox' },
        { pattern: /Chrome|CriOS/, name: 'Chrome' },
        { pattern: /Safari/, name: 'Safari' },
    ].find(({ pattern }) => pattern.test(ua))?.name;
    const os = [
        { pattern: /iPhone/, name: 'iPhone' },
        { pattern: /iPad|Macintosh(?=.*Mobile)/, name: 'iPad' },
        { pattern: /Android/, name: 'Android' },
        { pattern: /Mac/, name: 'Mac' },
        { pattern: /Windows/, name: 'Windows' },
    ].find(({ pattern }) => pattern.test(ua))?.name;

    return [browser, os].filter(Boolean).join(' - ');
}

export default function PasskeyRegister({ onSuccess }: { onSuccess: () => void }) {
    const t = useT();
    const { locale } = usePage().props;
    const addButtonRef = useRef<HTMLButtonElement>(null);
    const wasOpen = useRef(false);
    const [name, setName] = useState(suggestedName);
    const [showForm, setShowForm] = useState(false);
    const { register, cancel, isLoading, storing, error, cancelled, isSupported } = usePasskeyRegister({
        locale,
        onSuccess: () => {
            setShowForm(false);
            setName(suggestedName());
            onSuccess();
        },
    });

    useEffect(() => {
        if (wasOpen.current && !showForm) {
            addButtonRef.current?.focus();
        }

        wasOpen.current = showForm;
    }, [showForm]);

    function closeForm() {
        cancel();
        setShowForm(false);
    }

    async function handleSubmit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();

        if (name.trim()) {
            await register(name.trim());
        }
    }

    if (!isSupported) {
        return <p className="text-sm text-muted-foreground">{t('passkeys.unsupported')}</p>;
    }

    if (!showForm) {
        return (
            <Button
                ref={addButtonRef}
                variant="outline"
                onClick={() => setShowForm(true)}
                data-test="add-passkey-button"
            >
                <Fingerprint aria-hidden="true" />
                {t('passkeys.add')}
            </Button>
        );
    }

    return (
        <Card className="bg-muted/50">
            <CardContent>
                <form onSubmit={handleSubmit} className="space-y-4">
                    <FormField
                        id="passkey-name"
                        label={t('passkeys.name_label')}
                        hint={t('passkeys.name_hint')}
                        error={error ?? undefined}
                        type="text"
                        value={name}
                        maxLength={NAME_MAX}
                        required
                        onChange={(event) => setName(event.target.value)}
                        placeholder={t('passkeys.name_placeholder')}
                        autoFocus
                    />

                    <div role="status" className="text-sm text-muted-foreground">
                        {cancelled ? t('passkeys.cancelled') : null}
                    </div>

                    <div className="flex gap-2">
                        <Button type="submit" disabled={isLoading || !name.trim()} data-test="register-passkey-button">
                            {isLoading ? <Spinner /> : <KeyRound aria-hidden="true" />}
                            {isLoading ? t('passkeys.registering') : t('passkeys.register')}
                        </Button>
                        <Button type="button" variant="ghost" onClick={closeForm} disabled={storing}>
                            <X aria-hidden="true" />
                            {t('passkeys.cancel')}
                        </Button>
                    </div>
                </form>
            </CardContent>
        </Card>
    );
}
