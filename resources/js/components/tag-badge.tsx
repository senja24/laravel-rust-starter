import { Link } from '@inertiajs/react';
import { Tag } from 'lucide-react';

import { Badge } from '@/components/ui/badge';

export default function TagBadge({ slug, name }: { slug: string; name: string }) {
    return (
        <Badge variant="outline" icon={Tag} asChild className="min-h-6 px-2">
            <Link href={`/blog?tag=${encodeURIComponent(slug)}`} prefetch>
                {name}
            </Link>
        </Badge>
    );
}
