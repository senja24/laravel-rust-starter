import { Link, usePage } from '@inertiajs/react';
import { ArrowRight } from 'lucide-react';

import AppLogoIcon from '@/components/app-logo-icon';
import { Button } from '@/components/ui/button';
import { useT } from '@/i18n';

/** Abstract brand art in the starter kit's red, drawn from the layered site mark and the site name. */
function BrandArt({ name }: { name: string }) {
    return (
        <svg
            aria-hidden="true"
            className="absolute inset-0 size-full text-[#F53003] dark:text-[#F61500]"
            viewBox="0 0 438 364"
            preserveAspectRatio="xMidYMid slice"
            fill="none"
            xmlns="http://www.w3.org/2000/svg"
        >
            {[0, 1, 2, 3, 4].map((i) => (
                <path
                    key={i}
                    d={`M219 ${30 + i * 34} L${360 - i * 6} ${110 + i * 34} L219 ${190 + i * 34} L${78 + i * 6} ${110 + i * 34} Z`}
                    stroke="currentColor"
                    strokeWidth="1.5"
                    opacity={1 - i * 0.17}
                />
            ))}
            <path d="M219 84 L300 130 L219 176 L138 130 Z" fill="currentColor" />
            <text
                x="219"
                y="334"
                textAnchor="middle"
                fill="currentColor"
                fontSize="44"
                fontWeight="600"
                letterSpacing="-1"
            >
                {name}
            </text>
        </svg>
    );
}

export default function Hero() {
    const t = useT();
    const { name } = usePage().props;

    return (
        <section aria-labelledby="hero-title" className="flex w-full items-center justify-center px-6 lg:px-8">
            <div className="flex w-full max-w-[335px] flex-col-reverse lg:max-w-4xl lg:flex-row">
                <div className="flex flex-1 flex-col justify-center rounded-br-lg rounded-bl-lg bg-white p-6 pb-12 text-[13px] leading-[20px] shadow-[inset_0px_0px_0px_1px_rgba(26,26,0,0.16)] lg:rounded-tl-lg lg:rounded-br-none lg:p-20 dark:bg-[#161615] dark:text-[#EDEDEC] dark:shadow-[inset_0px_0px_0px_1px_#fffaed2d]">
                    <h1 id="hero-title" className="mb-1 font-medium">
                        {t('landing.hero.title')}
                    </h1>
                    <p className="mb-6 text-[#706f6c] dark:text-[#A1A09A]">{t('landing.hero.subtitle')}</p>
                    <Button asChild className="h-auto w-fit rounded-sm px-5 py-1.5">
                        <Link href="/blog" prefetch>
                            {t('landing.hero.cta')}
                            <ArrowRight aria-hidden="true" />
                        </Link>
                    </Button>
                </div>
                <div className="relative -mb-px aspect-[335/364] w-full shrink-0 overflow-hidden rounded-t-lg bg-[#fff2f2] lg:mb-0 lg:-ml-px lg:aspect-auto lg:min-h-[364px] lg:w-[438px] lg:rounded-t-none lg:rounded-r-lg dark:bg-[#1D0002]">
                    <BrandArt name={name} />
                    <AppLogoIcon className="absolute top-5 left-5 size-6 fill-current text-[#F53003] dark:text-[#F61500]" />
                    <div className="absolute inset-0 rounded-t-lg shadow-[inset_0px_0px_0px_1px_rgba(26,26,0,0.16)] lg:rounded-t-none lg:rounded-r-lg dark:shadow-[inset_0px_0px_0px_1px_#fffaed2d]" />
                </div>
            </div>
        </section>
    );
}
