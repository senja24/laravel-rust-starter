import { usePage } from '@inertiajs/react';

export type UseCurrentUrlReturn = {
    currentUrl: string;
    isCurrentUrl: (href: string) => boolean;
    isCurrentOrParentUrl: (href: string) => boolean;
};

export function useCurrentUrl(): UseCurrentUrlReturn {
    const currentUrl = usePage().url.split('?')[0] ?? '';

    return {
        currentUrl,
        isCurrentUrl: (href) => currentUrl === href,
        isCurrentOrParentUrl: (href) => currentUrl === href || currentUrl.startsWith(`${href}/`),
    };
}
