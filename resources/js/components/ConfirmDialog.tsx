import { useTranslation } from '../lang';
import Button from './Button';
import Dialog from './Dialog';

interface Props {
    open: boolean;
    onClose: () => void;
    onConfirm: () => void;
    title: string;
    description: string;
    confirmLabel: string;
    destructive?: boolean;
    processing?: boolean;
}

export default function ConfirmDialog({
    onConfirm,
    confirmLabel,
    destructive = false,
    processing = false,
    ...dialog
}: Props) {
    const { t } = useTranslation();

    return (
        <Dialog {...dialog}>
            <div className="flex justify-end gap-2">
                {/* Cancel takes the focus, so that Enter alone does not confirm. */}
                <Button variant="secondary" data-autofocus onClick={dialog.onClose}>
                    {t('ui.cancel')}
                </Button>
                <Button variant={destructive ? 'danger' : 'primary'} processing={processing} onClick={onConfirm}>
                    {confirmLabel}
                </Button>
            </div>
        </Dialog>
    );
}
