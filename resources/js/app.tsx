import '../css/app.css';
import { createInertiaApp, router, type ResolvedComponent } from '@inertiajs/react';
import { initializeTheme } from '@/hooks/use-appearance';
import type { PagePreparation } from '@/layouts/page-layout';
import { pageHeading } from '@/lib/focus';

void createInertiaApp({
    // The same lazy page resolver @inertiajs/vite generates, plus an optional `prepare` step so a page can load
    // code that depends on its props (the settings shell for staff) before it renders.
    resolve: async (name, page) => {
        const pages = import.meta.glob('./pages/**/*.tsx');
        const load = pages[`./pages/${name}.tsx`];

        if (!load) {
            throw new Error(`Page not found: ${name}`);
        }

        const module = (await load()) as { default: ResolvedComponent & { prepare?: PagePreparation } };

        if (page) {
            await module.default.prepare?.(page);
        }

        return module.default;
    },
    serverHead: true,
    progress: {
        color: '#4B5563',
    },
});

// Prefetched pages are cached for 30s; after any successful non-GET visit, drop them so lists never show stale data.
let mutationInFlight = false;
router.on('before', (event) => {
    if (event.detail.visit.method !== 'get') {
        mutationInFlight = true;
    }
});
router.on('success', () => {
    if (mutationInFlight) {
        router.flushAll();
        mutationInFlight = false;
    }
});
router.on('error', () => {
    mutationInFlight = false;
});

// After moving to another page, put focus on its heading so screen readers announce it. Skipped for the initial
// load and whenever the component and path are unchanged (partial reloads, table filters and pagination, form
// errors, the language switch), where moving focus would steal it from the control in use.
let currentPage: string | null = null;
router.on('navigate', (event) => {
    const { component, url } = event.detail.page;
    const next = `${component} ${url.split(/[?#]/)[0]}`;

    if (currentPage !== null && next !== currentPage) {
        pageHeading()?.focus({ preventScroll: true });
    }

    currentPage = next;
});

// Applies the saved appearance on load and follows system changes, as the Laravel starter kit does.
initializeTheme();

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
