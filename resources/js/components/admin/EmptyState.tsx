import type { LucideIcon } from 'lucide-react';
import type { ReactNode } from 'react';

type Props = { icon: LucideIcon; title: string; description: string; children?: ReactNode };

export default function EmptyState({ icon: Icon, title, description, children }: Props) {
    return (
        <div className="flex flex-col items-center justify-center gap-3 px-4 py-16 text-center">
            <span className="flex size-12 items-center justify-center rounded-full bg-muted text-muted-foreground">
                <Icon className="size-6" aria-hidden="true" />
            </span>
            <div className="flex flex-col gap-1">
                <h2 className="text-base font-medium">{title}</h2>
                <p className="max-w-sm text-sm text-muted-foreground">{description}</p>
            </div>
            {children}
        </div>
    );
}
