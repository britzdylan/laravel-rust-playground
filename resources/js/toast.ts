import { router } from '@inertiajs/react';
import { useSyncExternalStore } from 'react';

const DELAY = 100;
const DURATION = 6000;

let message: string | null = null;
let timer: ReturnType<typeof setTimeout> | undefined;
const listeners = new Set<() => void>();

function set(next: string | null): void {
    message = next;
    listeners.forEach((listener) => listener());
}

/** A response without a message leaves the toast on the screen until its time ends. */
function show(status: unknown): void {
    if (typeof status !== 'string' || status === '') {
        return;
    }

    clearTimeout(timer);
    set(null);

    // The live region of the new page must exist before its text, or screen readers do not
    // announce the text.
    timer = setTimeout(() => {
        set(status);
        timer = setTimeout(() => set(null), DURATION);
    }, DELAY);
}

export function dismissToast(): void {
    clearTimeout(timer);
    set(null);
}

/**
 * Takes the `status` of each server response. Page props also come back from the history on Back
 * and Forward, and those must not show an old message again.
 */
export function watchStatus(): void {
    let firstPage = true;

    router.on('navigate', (event) => {
        if (firstPage) {
            firstPage = false;
            show(event.detail.page.props.status);
        }
    });

    router.on('success', (event) => show(event.detail.page.props.status));
}

function subscribe(listener: () => void): () => void {
    listeners.add(listener);

    return () => listeners.delete(listener);
}

export function useToast(): string | null {
    return useSyncExternalStore(
        subscribe,
        () => message,
        () => null,
    );
}
