import { Trash2, X, type LucideIcon } from 'lucide-react';
import type { ComponentProps, FormEvent, ReactNode } from 'react';

import { Button } from '@/components/ui/button';
import {
    Dialog,
    DialogClose,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogTitle,
    DialogTrigger,
} from '@/components/ui/dialog';
import { Spinner } from '@/components/ui/spinner';

type Props = {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    /** Omit when the dialog is opened from elsewhere, such as a row menu that unmounts its items. */
    trigger?: ReactNode;
    title: string;
    description: ReactNode;
    confirmLabel: string;
    cancelLabel: string;
    confirmIcon?: LucideIcon;
    /** `destructive` unless the action only confirms, such as revealing secrets. */
    confirmVariant?: ComponentProps<typeof Button>['variant'];
    /** Blocks submitting while `children` hold an incomplete answer, such as a partial code. */
    confirmDisabled?: boolean;
    processing: boolean;
    onConfirm: () => void;
    confirmTestId?: string;
    onCloseAutoFocus?: ComponentProps<typeof DialogContent>['onCloseAutoFocus'];
    /** Extra fields, such as a password input, rendered between the description and the buttons. */
    children?: ReactNode;
};

/** The only destructive confirmation: the confirm button submits a form so Enter works inside `children`. */
export default function ConfirmDialog({
    open,
    onOpenChange,
    trigger,
    title,
    description,
    confirmLabel,
    cancelLabel,
    confirmIcon: ConfirmIcon = Trash2,
    confirmVariant = 'destructive',
    confirmDisabled = false,
    processing,
    onConfirm,
    confirmTestId,
    onCloseAutoFocus,
    children,
}: Props) {
    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();

        if (!processing && !confirmDisabled) {
            onConfirm();
        }
    }

    return (
        <Dialog open={open} onOpenChange={(next) => (next || !processing) && onOpenChange(next)}>
            {trigger && <DialogTrigger asChild>{trigger}</DialogTrigger>}
            <DialogContent
                role="alertdialog"
                onInteractOutside={(event) => event.preventDefault()}
                onCloseAutoFocus={onCloseAutoFocus}
            >
                <DialogTitle>{title}</DialogTitle>
                <DialogDescription>{description}</DialogDescription>
                <form onSubmit={submit} className="space-y-6">
                    {children}
                    <DialogFooter className="gap-2">
                        <DialogClose asChild>
                            <Button type="button" variant="secondary" disabled={processing}>
                                <X aria-hidden="true" />
                                {cancelLabel}
                            </Button>
                        </DialogClose>
                        <Button
                            type="submit"
                            variant={confirmVariant}
                            disabled={processing || confirmDisabled}
                            data-test={confirmTestId}
                        >
                            {processing ? <Spinner /> : <ConfirmIcon aria-hidden="true" />}
                            {confirmLabel}
                        </Button>
                    </DialogFooter>
                </form>
            </DialogContent>
        </Dialog>
    );
}
