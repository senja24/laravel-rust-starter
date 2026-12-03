import { useEffect, useState } from 'react';
import { cn } from '@/lib/utils';

import FormField, { Field } from '@/components/form-field';
import { Checkbox } from '@/components/ui/checkbox';
import { useT } from '@/i18n';

type Props = {
    file: File | null;
    onFileChange: (file: File | null) => void;
    currentUrl: string | null;
    remove: boolean;
    onRemoveChange: (remove: boolean) => void;
    error?: string;
    removeError?: string;
};

export default function ImageField({
    file,
    onFileChange,
    currentUrl,
    remove,
    onRemoveChange,
    error,
    removeError,
}: Props) {
    const t = useT();
    const [source, setSource] = useState<{ file: File | null; url: string | null }>({ file: null, url: null });
    const preview = source.url;

    // Derived while rendering (no effect-then-setState); the effect below only revokes superseded URLs.
    if (source.file !== file) {
        setSource({ file, url: file ? URL.createObjectURL(file) : null });
    }

    useEffect(() => {
        if (preview === null) {
            return;
        }

        return () => URL.revokeObjectURL(preview);
    }, [preview]);

    return (
        <div className="flex flex-col gap-3">
            <FormField
                id="featured_image"
                label={t('admin.posts.field.featured_image')}
                hint={t('admin.posts.field.featured_image_hint')}
                error={error}
                type="file"
                accept="image/jpeg,image/png,image/webp"
                onChange={(event) => onFileChange(event.target.files?.[0] ?? null)}
            />
            {file && preview ? (
                <figure className="flex flex-col gap-1">
                    <img src={preview} alt="" className="aspect-video w-full rounded-lg object-cover" />
                    <figcaption className="text-sm text-muted-foreground">
                        {t('admin.posts.field.new_image')}
                    </figcaption>
                </figure>
            ) : (
                currentUrl && (
                    <figure className="flex flex-col gap-1">
                        <img
                            src={currentUrl}
                            alt=""
                            className={cn('aspect-video w-full rounded-lg object-cover', remove && 'opacity-40')}
                        />
                        <figcaption className="text-sm text-muted-foreground">
                            {t('admin.posts.field.current_image')}
                        </figcaption>
                    </figure>
                )
            )}
            {currentUrl && (
                <Field
                    id="remove_featured_image"
                    variant="checkbox"
                    label={t('admin.posts.field.remove_image')}
                    error={removeError}
                >
                    {(control) => (
                        <Checkbox
                            {...control}
                            checked={remove}
                            disabled={file !== null}
                            onCheckedChange={(checked) => onRemoveChange(checked === true)}
                        />
                    )}
                </Field>
            )}
        </div>
    );
}
