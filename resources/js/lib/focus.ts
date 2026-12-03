/** Returns the page heading, or the main landmark, made focusable for when the element that had focus is gone. */
export function pageHeading(): HTMLElement | null {
    const target = document.querySelector<HTMLElement>('h1') ?? document.querySelector<HTMLElement>('main');

    target?.setAttribute('tabindex', '-1');

    return target;
}
