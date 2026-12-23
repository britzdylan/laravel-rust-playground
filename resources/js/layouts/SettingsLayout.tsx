import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { useTranslation } from '../lang';
import AppLayout from './AppLayout';

interface Props {
    title: string;
    description: string;
    children: ReactNode;
}

export default function SettingsLayout({ title, description, children }: Props) {
    const { url } = usePage();
    const { t } = useTranslation();
    // Each settings page adds one entry.
    const pages = [{ href: '/settings/appearance', label: t('settings.appearance.title') }];

    return (
        <AppLayout title={t('layout.settings')}>
            <div className="flex flex-col gap-6 md:flex-row md:gap-10">
                <nav aria-label={t('settings.navigation')} className="md:w-44 md:shrink-0">
                    <ul className="flex gap-1 overflow-x-auto text-sm md:flex-col">
                        {pages.map((page) => (
                            <li key={page.href}>
                                <Link
                                    href={page.href}
                                    aria-current={url.startsWith(page.href) ? 'page' : undefined}
                                    className="block rounded-md px-3 py-2 whitespace-nowrap hover:bg-ink/5 aria-[current=page]:bg-ink/8 aria-[current=page]:font-medium"
                                >
                                    {page.label}
                                </Link>
                            </li>
                        ))}
                    </ul>
                </nav>

                <section className="flex max-w-xl min-w-0 flex-1 flex-col gap-4">
                    <div>
                        <h2 className="text-lg font-semibold">{title}</h2>
                        <p className="text-sm text-muted">{description}</p>
                    </div>
                    {children}
                </section>
            </div>
        </AppLayout>
    );
}
