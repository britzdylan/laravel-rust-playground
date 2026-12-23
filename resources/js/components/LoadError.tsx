import { useTranslation } from '../lang';
import { Button } from './ui/button';
import { Empty, EmptyContent, EmptyDescription, EmptyHeader } from './ui/empty';

export default function LoadError({ onRetry }: { onRetry: () => void }) {
    const { t } = useTranslation();

    return (
        <Empty role="alert" className="border">
            <EmptyHeader>
                <EmptyDescription>{t('We could not load this.')}</EmptyDescription>
            </EmptyHeader>
            <EmptyContent>
                <Button variant="outline" onClick={onRetry}>
                    {t('Try again')}
                </Button>
            </EmptyContent>
        </Empty>
    );
}
