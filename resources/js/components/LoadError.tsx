import { useTranslation } from '../lang';
import Button from './Button';

export default function LoadError({ onRetry }: { onRetry: () => void }) {
    const { t } = useTranslation();

    return (
        <div role="alert" className="flex flex-col items-center gap-3 rounded-lg border border-line px-6 py-10">
            <p className="text-sm">{t('We could not load this.')}</p>
            <Button variant="secondary" onClick={onRetry}>
                {t('Try again')}
            </Button>
        </div>
    );
}
