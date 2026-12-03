import { useSyncExternalStore } from 'react';

/**
 * Toasts go through here so `sonner` (about 33 KB) is fetched only when the first toast is shown, not on every page
 * load. The first call asks the layout's `LazyToaster` to mount, and the toast is sent once a Toaster is listening,
 * because `sonner` drops toasts that arrive before one subscribes. If none mounts within a few seconds (no layout,
 * or the chunk failed to load) the toast is dropped and its listener removed.
 */
let requested = false;
let mounted = 0;
const listeners = new Set<() => void>();

function notify(): void {
    listeners.forEach((listener) => listener());
}

function subscribe(listener: () => void): () => void {
    listeners.add(listener);

    return () => {
        listeners.delete(listener);
    };
}

/** Whether a toast has ever been requested; `LazyToaster` mounts the real Toaster once it is. */
export function useToasterRequested(): boolean {
    return useSyncExternalStore(
        subscribe,
        () => requested,
        () => false,
    );
}

/** Called by the mounted Toaster; the returned function undoes it. */
export function registerToaster(): () => void {
    mounted += 1;
    notify();

    return () => {
        mounted -= 1;
    };
}

/** How long a toast waits for a Toaster to mount before it is dropped (a page with no layout, or a failed chunk). */
const MOUNT_TIMEOUT_MS = 5000;

function whenToasterMounted(): Promise<void> {
    return new Promise((resolve, reject) => {
        const finish = () => {
            listeners.delete(check);
            clearTimeout(timer);
        };
        const check = () => {
            if (mounted > 0) {
                finish();
                resolve();
            }
        };
        const timer = setTimeout(() => {
            finish();
            reject(new Error('No Toaster mounted; the toast was dropped.'));
        }, MOUNT_TIMEOUT_MS);

        listeners.add(check);
        check();
    });
}

let warned = false;

function warnOnce(error: unknown): void {
    if (import.meta.env.DEV && !warned) {
        warned = true;
        console.warn('A toast could not be shown.', error);
    }
}

async function show(message: string, kind: 'message' | 'error'): Promise<void> {
    requested = true;
    notify();

    try {
        const [{ toast: sonner }] = await Promise.all([import('sonner'), whenToasterMounted()]);

        if (kind === 'error') {
            sonner.error(message);
        } else {
            sonner(message);
        }
    } catch (error) {
        // A toast is a courtesy: a failed chunk or a page without a Toaster must never become an unhandled rejection.
        warnOnce(error);
    }
}

export const toast = Object.assign(
    (message: string): void => {
        void show(message, 'message');
    },
    {
        error: (message: string): void => {
            void show(message, 'error');
        },
    },
);
