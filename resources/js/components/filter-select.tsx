import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';

// Radix Select items cannot use an empty value, so this sentinel (never a valid slug) stands for "no filter".
const ALL = '__all__';

type Props = {
    id?: string;
    /** Accessible name; omit when a visible Label already points at `id`. */
    label?: string;
    value: string | null | undefined;
    /** Called with `null` when the "all" option is picked. */
    onChange: (value: string | null) => void;
    allLabel: string;
    options: { value: string; label: string }[];
    className?: string;
};

export default function FilterSelect({ id, label, value, onChange, allLabel, options, className }: Props) {
    return (
        <Select value={value ?? ALL} onValueChange={(next) => onChange(next === ALL ? null : next)}>
            <SelectTrigger id={id} className={className} aria-label={label}>
                <SelectValue />
            </SelectTrigger>
            <SelectContent>
                <SelectGroup>
                    <SelectItem value={ALL}>{allLabel}</SelectItem>
                    {options.map((option) => (
                        <SelectItem key={option.value} value={option.value}>
                            {option.label}
                        </SelectItem>
                    ))}
                </SelectGroup>
            </SelectContent>
        </Select>
    );
}
