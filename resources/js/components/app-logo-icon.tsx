import type { SVGAttributes } from 'react';

/** Abstract layered mark drawn for this site (not a third-party logo). */
export default function AppLogoIcon(props: SVGAttributes<SVGElement>) {
    return (
        <svg {...props} viewBox="0 0 40 42" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
            <path d="M20 2 36 10.5 20 19 4 10.5 20 2Z" />
            <path d="M4 17 20 25.5 36 17V22L20 30.5 4 22V17Z" />
            <path d="M4 28.5 20 37 36 28.5V33.5L20 42 4 33.5V28.5Z" />
        </svg>
    );
}
