import { lazy, Suspense } from 'react';

import ErrorBoundary from '@/components/error-boundary';
import { useToasterRequested } from '@/lib/toast';

const ToasterHost = lazy(() => import('@/components/toaster-host'));

/** Stands in for `Toaster` in layouts: renders nothing (and loads no `sonner`) until the first toast is requested. */
export default function LazyToaster() {
    return useToasterRequested() ? (
        <ErrorBoundary>
            <Suspense fallback={null}>
                <ToasterHost />
            </Suspense>
        </ErrorBoundary>
    ) : null;
}
