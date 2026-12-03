type Variant = 'default' | 'small' | 'large' | 'centered';

const headerClass: Record<Variant, string> = {
    default: 'mb-8 space-y-0.5',
    small: '',
    large: 'flex flex-col gap-2',
    centered: 'space-y-2 text-center',
};

const titleClass: Record<Variant, string> = {
    default: 'text-xl font-semibold tracking-tight',
    small: 'mb-0.5 text-base font-medium',
    large: 'text-3xl font-semibold tracking-tight',
    centered: 'text-xl font-medium',
};

const descriptionClass: Record<Variant, string> = {
    default: 'text-sm text-muted-foreground',
    small: 'text-sm text-muted-foreground',
    large: 'text-muted-foreground',
    centered: 'text-sm text-muted-foreground',
};

/** The one heading block: `small` is an h2 for sections, every other variant is the page h1. */
export default function Heading({
    title,
    description,
    variant = 'default',
}: {
    title: string;
    description?: string;
    variant?: Variant;
}) {
    const Title = variant === 'small' ? 'h2' : 'h1';

    return (
        <header className={headerClass[variant]}>
            <Title className={titleClass[variant]}>{title}</Title>
            {description && <p className={descriptionClass[variant]}>{description}</p>}
        </header>
    );
}
