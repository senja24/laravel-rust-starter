import TagFieldset from '@/components/admin/TagFieldset';
import { Field } from '@/components/form-field';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useT } from '@/i18n';
import type { Category, Locale, Tag } from '@/types';

type Props = {
    categories: Category[];
    tags: Tag[];
    language: Locale;
    categoryId: number | '';
    selected: number[];
    errors: { language?: string | undefined; category_id?: string | undefined; tags?: string | undefined };
    onLanguage: (language: Locale) => void;
    onCategory: (id: number) => void;
    onToggleTag: (id: number, checked: boolean) => void;
};

export default function OrganizationCard({
    categories,
    tags,
    language,
    categoryId,
    selected,
    errors,
    onLanguage,
    onCategory,
    onToggleTag,
}: Props) {
    const t = useT();

    return (
        <Card>
            <CardHeader>
                <CardTitle>
                    <h2>{t('admin.posts.section.organization')}</h2>
                </CardTitle>
            </CardHeader>
            <CardContent className="flex flex-col gap-5">
                <Field id="language" label={t('admin.posts.field.language')} error={errors.language}>
                    {(control) => (
                        <Select
                            name="language"
                            required
                            value={language}
                            onValueChange={(value) => onLanguage((value === 'en' ? 'en' : 'id') as Locale)}
                        >
                            <SelectTrigger className="w-full" {...control}>
                                <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                                <SelectGroup>
                                    <SelectItem value="id">{t('admin.language.id')}</SelectItem>
                                    <SelectItem value="en">{t('admin.language.en')}</SelectItem>
                                </SelectGroup>
                            </SelectContent>
                        </Select>
                    )}
                </Field>
                <Field id="category_id" label={t('admin.posts.field.category')} error={errors.category_id}>
                    {(control) => (
                        <Select
                            name="category_id"
                            required
                            value={categoryId === '' ? '' : String(categoryId)}
                            onValueChange={(value) => onCategory(Number(value))}
                        >
                            <SelectTrigger className="w-full" {...control}>
                                <SelectValue placeholder={t('admin.posts.field.category_placeholder')} />
                            </SelectTrigger>
                            <SelectContent>
                                <SelectGroup>
                                    {categories.map((category) => (
                                        <SelectItem key={category.id} value={String(category.id)}>
                                            {category.name}
                                        </SelectItem>
                                    ))}
                                </SelectGroup>
                            </SelectContent>
                        </Select>
                    )}
                </Field>
                <TagFieldset tags={tags} selected={selected} onToggle={onToggleTag} error={errors.tags} />
            </CardContent>
        </Card>
    );
}
