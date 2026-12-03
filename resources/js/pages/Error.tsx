import { Head } from '@inertiajs/react';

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
            <div className="flex min-h-screen items-center justify-center bg-background px-6 text-foreground">
                <main className="flex items-center gap-4 text-muted-foreground">
                    <span className="border-r border-border pr-4 text-lg font-medium text-foreground">
                        {error.status}
                    </span>
                    <p className="text-sm">{error.message}</p>
                </main>
            </div>
        </>
    );
}
