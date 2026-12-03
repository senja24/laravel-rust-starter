import { SearchIcon } from 'lucide-react';
import type { ComponentProps } from 'react';

import { Input } from '@/components/ui/input';
import { cn } from '@/lib/utils';

type Props = Omit<ComponentProps<typeof Input>, 'type'> & { label: string };

export default function SearchInput({ label, className, ...props }: Props) {
    return (
        <div className={cn('relative w-full sm:max-w-sm', className)}>
            <SearchIcon
                className="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground"
                aria-hidden="true"
            />
            <Input type="search" name="search" aria-label={label} className="h-9 pl-8" {...props} />
        </div>
    );
}
