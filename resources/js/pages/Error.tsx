import { Head, usePage } from '@inertiajs/react';

import { useTranslation } from '../lang';
import type { SharedProps } from '../types';

interface Props {
    error: {
        status: number;
    };
}

export default function Error({ error }: Props) {
    const { t } = useTranslation();
    const { name } = usePage<SharedProps>().props;

    function description(status: number): string {
        switch (status) {
            case 403:
                return t('Forbidden');
            case 404:
                return t('Not Found');
            case 419:
                return t('Page Expired');
            case 429:
                return t('Too Many Requests');
            case 500:
                return t('Server Error');
            case 503:
                return t('Service Unavailable');
            default:
                return t('Something went wrong.');
        }
    }

    const text = description(error.status);

    return (
        <>
            {/* The framework's title for an error page is English. This one replaces it. */}
            <Head title={`${text} · ${name}`} />

            <div className="flex min-h-screen items-center justify-center bg-surface px-6 text-ink">
                <main className="flex items-center gap-4 text-muted">
                    <span className="border-r border-line pr-4 text-lg font-medium text-ink">{error.status}</span>
                    <p className="text-sm">{text}</p>
                </main>
            </div>
        </>
    );
}
