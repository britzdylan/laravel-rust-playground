import { useEffect, useRef } from 'react';

/**
 * Shows a `<dialog>` as a modal while `open` is true. The browser then keeps the focus inside it,
 * closes it on Esc and gives the focus back. Put `data-autofocus` on the element to focus first.
 */
export function useModal(open: boolean) {
    const ref = useRef<HTMLDialogElement>(null);

    useEffect(() => {
        if (!open) {
            ref.current?.close();

            return;
        }

        ref.current?.showModal();
        ref.current?.querySelector<HTMLElement>('[data-autofocus]')?.focus();
    }, [open]);

    return ref;
}
