import { Link } from '@inertiajs/react';
import { ArrowLeftIcon } from 'lucide-react';
import type { ReactNode } from 'react';

import Heading from '@/components/heading';

type Props = {
    title: string;
    description?: string;
    back?: { href: string; label: string };
    actions?: ReactNode;
};

export default function PageHeader({ title, description, back, actions }: Props) {
    return (
        <div className="flex flex-col gap-3">
            {back && (
                <Link
                    href={back.href}
                    prefetch
                    className="inline-flex w-fit items-center gap-1.5 rounded-md text-sm text-muted-foreground transition-colors hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none"
                >
                    <ArrowLeftIcon className="size-4" aria-hidden="true" />
                    {back.label}
                </Link>
            )}
            <div className="flex flex-wrap items-start justify-between gap-4">
                <div className="[&_h1]:text-2xl [&>header]:mb-0">
                    <Heading title={title} {...(description === undefined ? {} : { description })} />
                </div>
                {actions && <div className="flex flex-wrap items-center gap-2">{actions}</div>}
            </div>
        </div>
    );
}
