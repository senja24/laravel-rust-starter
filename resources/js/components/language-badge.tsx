import { LanguagesIcon } from 'lucide-react';

import { Badge } from '@/components/ui/badge';

export default function LanguageBadge({ language }: { language: string }) {
    return (
        <Badge variant="outline" icon={LanguagesIcon} className="uppercase">
            {language}
        </Badge>
    );
}
