import { router } from '@inertiajs/react';
import { KeyRound } from 'lucide-react';
import { useEffect, useRef } from 'react';
import { toast } from '@/lib/toast';

import Heading from '@/components/heading';
import PasskeyItem from '@/components/passkey-item';
import PasskeyRegister from '@/components/passkey-register';
import { Card } from '@/components/ui/card';
import { useT } from '@/i18n';
import type { PasskeyItem as Passkey } from '@/types/settings';

export default function ManagePasskeys({
    passkeys,
    twoFactorEnabled,
}: {
    passkeys: Passkey[];
    twoFactorEnabled: boolean;
}) {
    const t = useT();
    const listRef = useRef<HTMLDivElement>(null);
    const previousCount = useRef(passkeys.length);

    useEffect(() => {
        if (passkeys.length < previousCount.current) {
            listRef.current?.focus();
        }

        previousCount.current = passkeys.length;
    }, [passkeys.length]);

    function handleDelete(id: number, onFinish: () => void) {
        router.delete(`/settings/security/passkeys/${id}`, {
            preserveScroll: true,
            onError: () => toast.error(t('passkeys.remove_failed')),
            onFinish,
        });
    }

    return (
        <div className="space-y-6">
            <Heading variant="small" title={t('passkeys.title')} description={t('passkeys.description')} />

            <Card
                ref={listRef}
                tabIndex={-1}
                role="region"
                aria-label={t('passkeys.title')}
                className="gap-0 py-0 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
                data-test="passkey-list"
            >
                {passkeys.length > 0 ? (
                    passkeys.map((passkey) => (
                        <PasskeyItem key={passkey.id} passkey={passkey} onDelete={handleDelete} />
                    ))
                ) : (
                    <div className="p-8 text-center text-base">
                        <div className="mx-auto mb-4 flex size-14 items-center justify-center rounded-2xl bg-muted">
                            <KeyRound className="size-7 text-muted-foreground" aria-hidden="true" />
                        </div>
                        <p className="font-medium">{t('passkeys.empty_title')}</p>
                        <p className="mt-1 text-sm text-muted-foreground">{t('passkeys.empty_description')}</p>
                    </div>
                )}
            </Card>

            <PasskeyRegister
                twoFactorEnabled={twoFactorEnabled}
                onSuccess={() => router.reload({ only: ['passkeys'] })}
            />
        </div>
    );
}
