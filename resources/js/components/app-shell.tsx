import type { ReactNode } from 'react';

import { SidebarProvider } from '@/components/ui/sidebar';
import { TooltipProvider } from '@/components/ui/tooltip';

/** Reads the `sidebar_state` cookie the sidebar writes itself; the app renders on the client, so no server prop is needed. */
function readSidebarOpen(): boolean {
    if (typeof document === 'undefined') {
        return true;
    }

    const match = document.cookie.match(/(?:^|;\s*)sidebar_state=(true|false)/);

    return match?.[1] !== 'false';
}

export function AppShell({ children }: { children: ReactNode }) {
    return (
        <TooltipProvider delayDuration={0}>
            <SidebarProvider defaultOpen={readSidebarOpen()}>{children}</SidebarProvider>
        </TooltipProvider>
    );
}
