import { router } from '@inertiajs/react';

import { toast } from './components/ui/toast';

// One message at a time: a new one takes the place of the old one.
const ID = 'status';
const DELAY = 100;
const DURATION = 6000;

let timer: ReturnType<typeof setTimeout> | undefined;

/** A response without a message leaves the toast on the screen until its time ends. */
function show(status: unknown): void {
    if (typeof status !== 'string' || status === '') {
        return;
    }

    clearTimeout(timer);
    toast.close(ID);

    // The live region of the new page must exist before its text, or screen readers do not
    // announce the text.
    timer = setTimeout(() => toast.add({ id: ID, title: status, timeout: DURATION }), DELAY);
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
