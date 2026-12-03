import { Link } from '@inertiajs/react';
import { ExternalLink } from 'lucide-react';
import type { AnchorHTMLAttributes, ComponentProps } from 'react';

import { useT } from '@/i18n';
import { cn } from '@/lib/utils';

type ExternalProps = { external: true; href: string } & Omit<AnchorHTMLAttributes<HTMLAnchorElement>, 'href'>;
type InternalProps = { external?: false } & ComponentProps<typeof Link>;
type Props = ExternalProps | InternalProps;

export default function TextLink(props: Props) {
    const t = useT();
    const classes = cn(
        'text-foreground underline decoration-neutral-300 underline-offset-4 transition-colors duration-300 ease-out hover:decoration-current! dark:decoration-neutral-500',
        props.className,
    );

    if (props.external) {
        const { external: _external, className: _className, children, ...anchorProps } = props;

        return (
            <a {...anchorProps} target="_blank" rel="noopener noreferrer" className={classes}>
                {children}
                <ExternalLink aria-hidden="true" className="mb-0.5 ml-1 inline size-3" />
                <span className="sr-only">{t('common.opens_new_tab')}</span>
            </a>
        );
    }

    const { external: _external, className: _className, children, ...linkProps } = props;

    return (
        <Link prefetch {...linkProps} className={classes}>
            {children}
        </Link>
    );
}
