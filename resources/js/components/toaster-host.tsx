import { useEffect } from 'react';

import { Toaster } from '@/components/ui/sonner';
import { registerToaster } from '@/lib/toast';

/** The real Toaster plus the signal `lib/toast` waits for; only `LazyToaster` imports it. */
export default function ToasterHost() {
    useEffect(() => registerToaster(), []);

    return <Toaster />;
}
