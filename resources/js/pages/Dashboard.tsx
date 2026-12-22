import { Head, Link, usePage } from '@inertiajs/react';

import { useTranslation } from '../lang';
import type { SharedProps } from '../types';

export default function Dashboard() {
    const { auth, status } = usePage<SharedProps>().props;
    const { t } = useTranslation();

    return (
        <>
            <Head title={t('dashboard.title')} />

            <div className="min-h-screen bg-[#FDFDFC] text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
                <header className="flex items-center justify-between border-b border-[#e3e3e0] px-6 py-4 dark:border-[#3E3E3A]">
                    <span className="font-medium">{t('dashboard.title')}</span>
                    <Link href="/logout" method="post" as="button" className="text-sm underline underline-offset-4">
                        {t('auth.logout')}
                    </Link>
                </header>

                <main className="flex flex-col gap-4 px-6 py-8">
                    {status && (
                        <div role="status" className="text-sm text-green-700 dark:text-green-300">
                            {status}
                        </div>
                    )}
                    <h1 className="text-2xl font-semibold">
                        {t('dashboard.greeting', { name: auth.user?.first_name ?? '' })}
                    </h1>
                    <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">
                        {t('dashboard.signed_in_as', { email: auth.user?.email ?? '' })}
                    </p>
                </main>
            </div>
        </>
    );
}
