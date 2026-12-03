import { Eye, EyeOff } from 'lucide-react';
import type { ComponentProps, Ref } from 'react';
import { useState } from 'react';

import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { useT } from '@/i18n';
import { cn } from '@/lib/utils';

export default function PasswordInput({
    className,
    ref,
    ...props
}: Omit<ComponentProps<'input'>, 'type'> & { ref?: Ref<HTMLInputElement> }) {
    const t = useT();
    const [showPassword, setShowPassword] = useState(false);

    return (
        <div className="relative">
            <Input type={showPassword ? 'text' : 'password'} className={cn('pr-10', className)} ref={ref} {...props} />
            <Button
                type="button"
                variant="ghost"
                onClick={() => setShowPassword((prev) => !prev)}
                className="absolute inset-y-0 right-0 h-auto rounded-l-none px-3 text-muted-foreground hover:bg-transparent hover:text-foreground dark:hover:bg-transparent"
                aria-label={showPassword ? t('common.hide_password') : t('common.show_password')}
            >
                {showPassword ? <EyeOff className="size-4" /> : <Eye className="size-4" />}
            </Button>
        </div>
    );
}
