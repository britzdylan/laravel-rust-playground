import { useTranslation } from '../lang';
import { Button } from './ui/button';
import { Empty, EmptyContent, EmptyDescription, EmptyHeader } from './ui/empty';

export default function LoadError({ onRetry }: { onRetry: () => void }) {
    const { t } = useTranslation();

    return (
        <Empty role="alert" className="border">
            <EmptyHeader>
                <EmptyDescription>{t('ui.load_error.message')}</EmptyDescription>
            </EmptyHeader>
            <EmptyContent>
                <Button variant="outline" onClick={onRetry}>
                    {t('ui.load_error.retry')}
                </Button>
            </EmptyContent>
        </Empty>
    );
}
