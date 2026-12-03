import type { ComponentProps, ReactNode } from 'react';

import Pagination from '@/components/Pagination';
import { Card } from '@/components/ui/card';
import { Table } from '@/components/ui/table';
import { useT } from '@/i18n';
import { cn } from '@/lib/utils';
import type { Paginator } from '@/types';

export function DataCard({ className, ...props }: ComponentProps<typeof Card>) {
    return <Card className={cn('gap-0 py-0', className)} {...props} />;
}

export function DataToolbar({ children }: { children: ReactNode }) {
    return (
        <div role="search" className="flex flex-col gap-2 border-b p-4 sm:flex-row sm:items-center">
            {children}
        </div>
    );
}

export function DataTable({ className, ...props }: ComponentProps<typeof Table>) {
    return (
        <Table
            className={cn(
                'text-sm [&_td]:px-4 [&_td]:py-3 [&_th]:h-11 [&_th]:px-4 [&_th]:text-muted-foreground',
                className,
            )}
            {...props}
        />
    );
}

export function DataFooter({ page, only }: { page: Paginator<unknown>; only?: string[] }) {
    const t = useT();

    if (page.total === 0) {
        return null;
    }

    const summary = t('admin.table.showing')
        .replace('{from}', () => String(page.from ?? 0))
        .replace('{to}', () => String(page.to ?? 0))
        .replace('{total}', () => String(page.total));

    return (
        <div className="flex flex-col gap-3 border-t px-4 py-3 sm:flex-row sm:items-center sm:justify-between">
            <p className="text-sm text-muted-foreground">{summary}</p>
            <Pagination links={page.links} {...(only !== undefined && { only })} />
        </div>
    );
}
