import { router } from '@inertiajs/react';
import { useCallback, useEffect, useRef, useState } from 'react';

type Filters = Record<string, string | null>;

const DEBOUNCE_MS = 300;

/**
 * Server-side table filters: the search term is debounced, the other filters apply immediately.
 * Empty values are left out of the URL, and every change drops `page` so results restart at page one.
 * `only` names the props the table needs (its rows and `filters`), so a visit is a partial reload that leaves the
 * rest, shared props included, as they are.
 */
export function useTableFilters(url: string, filters: Filters, only: string[]) {
    const initialSearch = filters['search'] ?? '';
    const [search, setSearch] = useState(initialSearch);
    // The search term last sent to (or received from) the server.
    const applied = useRef(initialSearch);
    // The filters of the most recent visit, so a pending timer never merges with stale props.
    const latest = useRef<Filters>(filters);
    const serverFilters = JSON.stringify(filters);
    const onlyKey = only.join(',');

    const visit = useCallback(
        (patch: Filters, replaceAll = false) => {
            const next = replaceAll ? patch : { ...latest.current, ...patch };
            const term = (next['search'] ?? '').trim();

            applied.current = term;
            latest.current = { ...next, search: term };

            const query = Object.fromEntries(
                Object.entries(latest.current).filter(([, value]) => value && value !== 'all'),
            );

            router.get(url, query, {
                only: onlyKey.split(','),
                preserveState: true,
                preserveScroll: true,
                replace: true,
            });
        },
        [url, onlyKey],
    );

    // Follow changes that did not come from this input, such as a dashboard link or the back button.
    useEffect(() => {
        const incoming: Filters = JSON.parse(serverFilters);
        const term = (incoming['search'] ?? '').trim();

        latest.current = incoming;

        if (term !== applied.current) {
            applied.current = term;
            setSearch(term);
        }
    }, [serverFilters]);

    useEffect(() => {
        const term = search.trim();

        if (term === applied.current) {
            return;
        }

        const timer = setTimeout(() => visit({ search: term }), DEBOUNCE_MS);

        return () => clearTimeout(timer);
    }, [search, visit]);

    return {
        search,
        setSearch,
        change: (name: string, value: string) => visit({ search, [name]: value }),
        clear: () => {
            setSearch('');
            visit({}, true);
        },
        active: Object.values(filters).some((value) => value) || search.trim() !== '',
    };
}
