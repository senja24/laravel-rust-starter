import { lazy, Suspense, useState, type KeyboardEvent } from 'react';

import AppearanceTrigger from '@/components/appearance-trigger';
import ErrorBoundary from '@/components/error-boundary';

const loadDropdown = () => import('@/components/appearance-menu-dropdown');
const AppearanceMenuDropdown = lazy(loadDropdown);

/**
 * Icon button with a light / dark / system menu, used where there is no user menu. It is a plain button until first
 * used (hover or focus fetches the menu code, so the first open is instant); click, Enter, Space or ArrowDown, the
 * keys Radix's own trigger opens on, then load and open the real dropdown. The tree is always the same
 * boundary and Suspense, whose fallback is this same button, so a slow chunk shows no visible change.
 */
export default function AppearanceMenu() {
    const [activated, setActivated] = useState(false);

    function onKeyDown(event: KeyboardEvent<HTMLButtonElement>) {
        // Enter and Space already click a button; ArrowDown is the extra key Radix opens a menu on.
        if (event.key === 'ArrowDown') {
            event.preventDefault();
            setActivated(true);
        }
    }

    const plain = (
        <AppearanceTrigger
            aria-haspopup="menu"
            aria-expanded={activated}
            onClick={() => setActivated(true)}
            onKeyDown={onKeyDown}
            onPointerEnter={() => void loadDropdown()}
            onFocus={() => void loadDropdown()}
        />
    );

    return (
        <ErrorBoundary fallback={<AppearanceTrigger aria-haspopup="menu" aria-expanded={false} />}>
            <Suspense fallback={plain}>{activated ? <AppearanceMenuDropdown defaultOpen /> : plain}</Suspense>
        </ErrorBoundary>
    );
}
