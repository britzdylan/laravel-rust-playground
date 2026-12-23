import { usePage } from '@inertiajs/react';

import { useTranslation } from '../lang';
import AppLayout from '../layouts/AppLayout';
import type { SharedProps } from '../types';

export default function Dashboard() {
    const { auth } = usePage<SharedProps>().props;
    const { t } = useTranslation();

    return (
        <AppLayout title={t('dashboard.title')}>
            <h2 className="text-2xl font-semibold">{t('dashboard.greeting', { name: auth.user?.first_name ?? '' })}</h2>
            <p className="text-sm text-muted-foreground">
                {t('dashboard.signed_in_as', { email: auth.user?.email ?? '' })}
            </p>
        </AppLayout>
    );
}
