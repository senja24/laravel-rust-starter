import { usePage } from '@inertiajs/react';
import { KeyRound, Trash2 } from 'lucide-react';
import { useState } from 'react';

import ConfirmDialog from '@/components/confirm-dialog';
import { Button } from '@/components/ui/button';
import { useT } from '@/i18n';
import { formatDate } from '@/lib/format';
import type { PasskeyItem as Passkey } from '@/types/settings';

type Props = {
    passkey: Passkey;
    onDelete: (id: number, onFinish: () => void) => void;
};

export default function PasskeyItem({ passkey, onDelete }: Props) {
    const t = useT();
    const { locale } = usePage().props;
    const [open, setOpen] = useState(false);
    const [isDeleting, setIsDeleting] = useState(false);

    function handleDelete() {
        setIsDeleting(true);
        onDelete(passkey.id, () => setIsDeleting(false));
    }

    return (
        <div className="flex items-center justify-between border-b p-4 last:border-b-0" data-test="passkey-item">
            <div className="flex items-center gap-4">
                <div className="flex size-10 shrink-0 items-center justify-center rounded-xl bg-muted">
                    <KeyRound className="size-5 text-muted-foreground" aria-hidden="true" />
                </div>
                <div className="space-y-1">
                    <p className="font-medium tracking-tight">{passkey.name}</p>
                    <p className="text-sm text-muted-foreground">
                        {t('passkeys.added')} {formatDate(passkey.created_at, locale)}
                        {passkey.last_used_at && (
                            <>
                                <span className="mx-1 text-muted-foreground/50" aria-hidden="true">
                                    /
                                </span>
                                {t('passkeys.last_used')} {formatDate(passkey.last_used_at, locale)}
                            </>
                        )}
                    </p>
                </div>
            </div>

            <ConfirmDialog
                open={open}
                onOpenChange={setOpen}
                trigger={
                    <Button
                        variant="ghost"
                        size="sm"
                        className="text-destructive hover:bg-destructive/10 hover:text-destructive"
                        aria-label={`${t('passkeys.remove')}: ${passkey.name}`}
                    >
                        <Trash2 className="size-4" aria-hidden="true" />
                    </Button>
                }
                title={t('passkeys.remove_title')}
                description={
                    <>
                        <span className="font-medium text-foreground">{passkey.name}</span>
                        <span aria-hidden="true"> - </span>
                        {t('passkeys.remove_description')}
                    </>
                }
                confirmLabel={isDeleting ? t('passkeys.removing') : t('passkeys.remove')}
                cancelLabel={t('passkeys.cancel')}
                processing={isDeleting}
                onConfirm={handleDelete}
            />
        </div>
    );
}
