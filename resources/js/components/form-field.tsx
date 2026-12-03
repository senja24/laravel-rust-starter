import { usePage } from '@inertiajs/react';
import { useId, type ComponentProps, type ComponentType, type ReactNode } from 'react';

import InputError from '@/components/input-error';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { tr } from '@/i18n';
import { cn } from '@/lib/utils';

type Control = { id: string; 'aria-invalid': true | undefined; 'aria-describedby': string | undefined };

type BaseFieldProps = {
    /** DOM id for the control, hint and error; generated with useId() when omitted. */
    id?: string;
    label: ReactNode;
    /** Raw server error; translated through tr() when it is a known key. */
    error?: string | undefined;
    hint?: ReactNode;
    footer?: ReactNode;
    className?: string;
    children: (control: Control) => ReactNode;
};

type StackedFieldProps = BaseFieldProps & {
    variant?: 'stacked';
    labelClassName?: string | undefined;
    labelExtra?: ReactNode;
};

/** The label sits beside the control. */
type CheckboxFieldProps = BaseFieldProps & {
    variant: 'checkbox';
    labelClassName?: string | undefined;
    labelExtra?: never;
};

/** The controls are wrapped in a fieldset with a legend, so label styling and extras do not apply. */
type GroupFieldProps = BaseFieldProps & {
    variant: 'group';
    labelClassName?: never;
    labelExtra?: never;
};

type FieldProps = StackedFieldProps | CheckboxFieldProps | GroupFieldProps;

/** Label, control, optional hint and InputError wired together by `${id}-hint` and `${id}-error`. */
export function Field({
    id: givenId,
    label,
    labelClassName,
    error,
    hint,
    labelExtra,
    footer,
    variant = 'stacked',
    className,
    children,
}: FieldProps) {
    const { locale } = usePage().props;
    const generatedId = useId();
    const id = givenId ?? generatedId;
    const describedBy = [hint ? `${id}-hint` : null, error ? `${id}-error` : null].filter(Boolean).join(' ');
    const control = children({
        id,
        'aria-invalid': error ? true : undefined,
        'aria-describedby': describedBy || undefined,
    });
    const notes = (
        <>
            {hint && (
                <p id={`${id}-hint`} className="text-sm text-muted-foreground">
                    {hint}
                </p>
            )}
            <InputError id={`${id}-error`} message={error && tr(error, locale)} />
            {footer}
        </>
    );

    if (variant === 'group') {
        return (
            <fieldset
                className={cn('flex flex-col gap-2', className)}
                aria-describedby={error ? `${id}-error` : undefined}
            >
                <legend className="mb-2 text-sm leading-none font-medium">{label}</legend>
                {control}
                {notes}
            </fieldset>
        );
    }

    const labelNode = (
        <Label id={`${id}-label`} htmlFor={id} className={labelClassName}>
            {label}
        </Label>
    );

    if (variant === 'checkbox') {
        return (
            <div className={cn('grid gap-1', className)}>
                <div className="flex items-center gap-2">
                    {control}
                    {labelNode}
                </div>
                {notes}
            </div>
        );
    }

    return (
        <div className={cn('grid gap-2', className)}>
            {labelExtra ? (
                <div className="flex items-center">
                    {labelNode}
                    {labelExtra}
                </div>
            ) : (
                labelNode
            )}
            {control}
            {notes}
        </div>
    );
}

type FormFieldProps = Omit<ComponentProps<'input'>, 'id' | 'children'> &
    Omit<StackedFieldProps, 'children' | 'className' | 'variant'> & { as?: ComponentType<ComponentProps<'input'>> };

/** Field around an input; `as` swaps in PasswordInput. `name` defaults to the given id. */
export default function FormField({
    id,
    name = id,
    label,
    labelClassName,
    error,
    hint,
    labelExtra,
    footer,
    as: Control = Input,
    ...props
}: FormFieldProps) {
    return (
        <Field
            id={id}
            label={label}
            labelClassName={labelClassName}
            error={error}
            hint={hint}
            labelExtra={labelExtra}
            footer={footer}
        >
            {(control) => (
                <Control
                    name={name}
                    {...props}
                    {...control}
                    aria-describedby={
                        [control['aria-describedby'], props['aria-describedby']].filter(Boolean).join(' ') || undefined
                    }
                />
            )}
        </Field>
    );
}
