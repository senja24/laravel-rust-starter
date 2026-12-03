import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';
import { initializeTheme } from '@/hooks/use-appearance';

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#4B5563',
    },
});

// Applies the saved appearance on load and follows system changes, as the Laravel starter kit does.
initializeTheme();

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
