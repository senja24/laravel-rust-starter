import { Field } from '@/components/form-field';
import { Checkbox } from '@/components/ui/checkbox';
import { ScrollArea } from '@/components/ui/scroll-area';
import { useT } from '@/i18n';
import { cn } from '@/lib/utils';
import type { Tag } from '@/types';

type Props = {
    tags: Tag[];
    selected: number[];
    onToggle: (id: number, checked: boolean) => void;
    error: string | undefined;
};

export default function TagFieldset({ tags, selected, onToggle, error }: Props) {
    const t = useT();

    return (
        <Field id="tag_ids" variant="group" label={t('admin.posts.field.tags')} error={error}>
            {() =>
                tags.length === 0 ? (
                    <p className="text-sm text-muted-foreground">{t('admin.posts.field.no_tags')}</p>
                ) : (
                    <ScrollArea className={cn('rounded-lg border', tags.length > 6 && 'h-44')}>
                        <ul className="flex flex-col gap-2.5 p-3">
                            {tags.map((tag) => (
                                <li key={tag.id}>
                                    <Field
                                        id={`tag-${tag.id}`}
                                        variant="checkbox"
                                        label={tag.name}
                                        labelClassName="font-normal"
                                    >
                                        {(control) => (
                                            <Checkbox
                                                {...control}
                                                checked={selected.includes(tag.id)}
                                                onCheckedChange={(checked) => onToggle(tag.id, checked === true)}
                                            />
                                        )}
                                    </Field>
                                </li>
                            ))}
                        </ul>
                    </ScrollArea>
                )
            }
        </Field>
    );
}
