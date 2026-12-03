import { Component, type ErrorInfo, type ReactNode } from 'react';

/**
 * Keeps a failed lazy chunk (a flaky network, or a deploy that replaced the file) from unmounting the page: the
 * subtree is replaced by `fallback`, which is nothing by default. Used around optional, lazily loaded UI.
 */
export default class ErrorBoundary extends Component<
    { fallback?: ReactNode; children: ReactNode },
    { failed: boolean }
> {
    override state = { failed: false };

    static getDerivedStateFromError(): { failed: boolean } {
        return { failed: true };
    }

    override componentDidCatch(error: Error, info: ErrorInfo): void {
        if (import.meta.env.DEV) {
            console.error('A lazily loaded component failed to render.', error, info.componentStack);
        }
    }

    override render(): ReactNode {
        return this.state.failed ? (this.props.fallback ?? null) : this.props.children;
    }
}
