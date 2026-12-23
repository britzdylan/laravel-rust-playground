import { usePage } from '@inertiajs/react';

import { useTranslation } from '../lang';
import AppLayout from '../layouts/AppLayout';
import type { SharedProps } from '../types';

export default function Dashboard() {
    const { auth } = usePage<SharedProps>().props;
    const { t } = useTranslation();

    return (
        <AppLayout title={t('Dashboard')}>
            <h2 className="text-2xl font-semibold">{t('Hello, :name', { name: auth.user?.first_name ?? '' })}</h2>
            <p className="text-sm text-muted-foreground">
                {t("You're signed in as :email.", { email: auth.user?.email ?? '' })}
            </p>
        </AppLayout>
    );
}
