import { useId, type ReactNode } from 'react';

import { useTranslation } from '../lang';
import { CloseIcon } from './icons';
import { useModal } from './useModal';

interface Props {
    open: boolean;
    onClose: () => void;
    title: string;
    description?: string;
    children?: ReactNode;
}

export default function Dialog({ open, onClose, title, description, children }: Props) {
    const { t } = useTranslation();
    const dialog = useModal(open);
    const titleId = useId();
    const descriptionId = useId();

    return (
        <dialog
            ref={dialog}
            onClose={onClose}
            aria-labelledby={titleId}
            aria-describedby={description ? descriptionId : undefined}
            className="m-auto w-[min(28rem,calc(100vw-2rem))] rounded-lg border border-line bg-surface text-ink shadow-xl backdrop:bg-black/50"
        >
            <div className="flex flex-col gap-4 p-6">
                <div className="flex items-start justify-between gap-4">
                    <h2 id={titleId} className="text-lg font-semibold">
                        {title}
                    </h2>
                    <button type="button" onClick={onClose} aria-label={t('ui.close')} className="rounded-md p-1">
                        <CloseIcon />
                    </button>
                </div>
                {description && (
                    <p id={descriptionId} className="text-sm text-muted">
                        {description}
                    </p>
                )}
                {children}
            </div>
        </dialog>
    );
}
