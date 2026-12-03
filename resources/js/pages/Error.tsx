import { Head } from '@inertiajs/react';

import TextLink from '@/components/text-link';
import { useT, type TKey } from '@/i18n';
import PublicLayout from '@/layouts/public-layout';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

const copy = {
    403: { title: 'error_page.403.title', description: 'error_page.403.description' },
    404: { title: 'error_page.404.title', description: 'error_page.404.description' },
    419: { title: 'error_page.419.title', description: 'error_page.419.description' },
    429: { title: 'error_page.429.title', description: 'error_page.429.description' },
    500: { title: 'error_page.500.title', description: 'error_page.500.description' },
    503: { title: 'error_page.503.title', description: 'error_page.503.description' },
} satisfies Record<number, { title: TKey; description: TKey }>;

const fallback: { title: TKey; description: TKey } = {
    title: 'error_page.default.title',
    description: 'error_page.default.description',
};

/** Shows a translated title and description per status; the server's own message is never rendered, as it can carry internals. */
export default function Error({ error }: Props) {
    const t = useT();
    const { title, description } =
        (copy as Record<number, { title: TKey; description: TKey }>)[error.status] ?? fallback;

    return (
        <>
            <Head title={`${error.status} ${t(title)}`} />
            <div className="flex min-h-[50vh] items-center justify-center px-6 text-foreground">
                <div className="flex flex-col items-center gap-4 text-center sm:flex-row sm:text-left">
                    <p className="text-4xl font-medium sm:border-r sm:border-border sm:pr-4">{error.status}</p>
                    <div className="flex flex-col gap-2">
                        <h1 className="text-lg font-medium">{t(title)}</h1>
                        <p className="text-sm text-muted-foreground">{t(description)}</p>
                        <TextLink href="/" className="w-fit self-center text-sm sm:self-start">
                            {t('error_page.home')}
                        </TextLink>
                    </div>
                </div>
            </div>
        </>
    );
}

Error.layout = PublicLayout;
