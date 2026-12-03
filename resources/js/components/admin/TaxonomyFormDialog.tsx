import { useForm } from '@inertiajs/react';
import { Plus, Save, X } from 'lucide-react';
import { useState, type FormEvent } from 'react';

import FormField from '@/components/form-field';
import { Button } from '@/components/ui/button';
import {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
} from '@/components/ui/dialog';
import { Spinner } from '@/components/ui/spinner';
import { useT } from '@/i18n';
import { slugify } from '@/lib/slug';
import type { Category } from '@/types';

type Props = {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    baseUrl: string;
    /** The row being edited; null creates a new one. */
    item: Category | null;
    title: string;
    description: string;
    /** Where focus goes on close; Radix only restores it for a DialogTrigger, and this dialog has none. */
    returnFocus: () => HTMLElement | null;
    /** Used when `returnFocus` finds nothing attached, e.g. the row was filtered or re-sorted away. */
    fallbackFocus: () => HTMLElement | null;
};

export default function TaxonomyFormDialog({
    open,
    onOpenChange,
    baseUrl,
    item,
    title,
    description,
    returnFocus,
    fallbackFocus,
}: Props) {
    return (
        <Dialog open={open} onOpenChange={onOpenChange}>
            <DialogContent
                onCloseAutoFocus={(event) => {
                    event.preventDefault();
                    const target = returnFocus();

                    (target?.isConnected ? target : fallbackFocus())?.focus();
                }}
            >
                {/* Mounted per open, so each open starts from a fresh form. */}
                <TaxonomyForm
                    baseUrl={baseUrl}
                    item={item}
                    title={title}
                    description={description}
                    onClose={() => onOpenChange(false)}
                />
            </DialogContent>
        </Dialog>
    );
}

function TaxonomyForm({
    baseUrl,
    item,
    title,
    description,
    onClose,
}: Omit<Props, 'open' | 'onOpenChange' | 'returnFocus' | 'fallbackFocus'> & { onClose: () => void }) {
    const t = useT();
    const [slugEdited, setSlugEdited] = useState(item !== null);
    const form = useForm({ name: item?.name ?? '', slug: item?.slug ?? '' });

    function changeName(name: string) {
        form.setData((data) => ({ ...data, name, slug: slugEdited ? data.slug : slugify(name) }));
    }

    function changeSlug(slug: string) {
        setSlugEdited(item !== null || slug !== '');
        form.setData('slug', slug);
    }

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();

        if (form.processing) {
            return;
        }

        // Keeping the page state lets the dialog close on its own so focus returns to where it opened from.
        const options = { preserveScroll: true, preserveState: true, onSuccess: onClose };

        if (item) {
            form.put(`${baseUrl}/${item.id}`, options);
        } else {
            form.post(baseUrl, options);
        }
    }

    const SubmitIcon = item ? Save : Plus;

    return (
        <form onSubmit={submit} className="flex flex-col gap-4">
            <DialogHeader>
                <DialogTitle>{title}</DialogTitle>
                <DialogDescription>{description}</DialogDescription>
            </DialogHeader>
            <FormField
                name="name"
                label={t('admin.taxonomy.field.name')}
                error={form.errors.name}
                required
                maxLength={255}
                value={form.data.name}
                onChange={(event) => changeName(event.target.value)}
            />
            <FormField
                name="slug"
                label={t('admin.taxonomy.field.slug')}
                error={form.errors.slug}
                required
                maxLength={255}
                value={form.data.slug}
                onChange={(event) => changeSlug(event.target.value)}
            />
            <DialogFooter>
                <Button type="button" variant="outline" onClick={onClose}>
                    <X aria-hidden="true" />
                    {t('admin.actions.cancel')}
                </Button>
                <Button type="submit" disabled={form.processing}>
                    {form.processing ? <Spinner /> : <SubmitIcon aria-hidden="true" />}
                    {item ? t('admin.actions.save') : t('admin.actions.create')}
                </Button>
            </DialogFooter>
        </form>
    );
}
