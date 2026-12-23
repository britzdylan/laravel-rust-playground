import { useTranslation } from '../lang';
import { dismissToast, useToast } from '../toast';
import { CloseIcon } from './icons';

export default function Toast() {
    const { t } = useTranslation();
    const message = useToast();

    return (
        <div role="status" className="pointer-events-none fixed inset-x-4 bottom-4 z-20 flex justify-end">
            {message && (
                <div className="pointer-events-auto flex max-w-sm items-start gap-3 rounded-md border border-line bg-surface px-4 py-3 text-sm shadow-lg">
                    <p>{message}</p>
                    <button type="button" onClick={dismissToast} aria-label={t('ui.dismiss')} className="rounded-md">
                        <CloseIcon />
                    </button>
                </div>
            )}
        </div>
    );
}
