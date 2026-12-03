import { Head } from '@inertiajs/react';

import PublicLayout from '@/layouts/public-layout';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <>
            <Head title={String(error.status)} />
            <div className="flex min-h-[50vh] items-center justify-center px-6 text-foreground">
                <div className="flex items-center gap-4 text-muted-foreground">
                    <h1 className="border-r border-border pr-4 text-lg font-medium text-foreground">{error.status}</h1>
                    <p className="text-sm">{error.message}</p>
                </div>
            </div>
        </>
    );
}

Error.layout = PublicLayout;
