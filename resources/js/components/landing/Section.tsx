import type { ReactNode } from 'react';

import { cn } from '@/lib/utils';

type Props = { id: string; title: string; subtitle?: string; action?: ReactNode; children: ReactNode };

/** Landing section shell: labelled landmark plus the heading block; `action` sits beside the heading. */
export default function Section({ id, title, subtitle, action, children }: Props) {
    const heading = (
        <>
            <h2 id={`${id}-title`} className="text-xl font-semibold tracking-tight">
                {title}
            </h2>
            {subtitle && <p className="text-sm text-muted-foreground">{subtitle}</p>}
        </>
    );

    return (
        <section id={id} aria-labelledby={`${id}-title`} className="mx-auto w-full max-w-5xl px-6 pt-24 lg:px-8">
            {action ? (
                <div className="mb-8 flex flex-wrap items-end justify-between gap-4">
                    <div className="space-y-0.5">{heading}</div>
                    {action}
                </div>
            ) : (
                <div className={cn('mb-8', subtitle && 'space-y-0.5')}>{heading}</div>
            )}
            {children}
        </section>
    );
}
