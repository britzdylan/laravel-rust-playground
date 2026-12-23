import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { buttonVariants } from '../components/ui/button';
import { useTranslation } from '../lang';
import { cn } from '../lib/utils';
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
                    {/* The padding keeps the focus ring inside the scroll container. */}
                    <ul className="-m-1 flex gap-1 overflow-x-auto p-1 md:flex-col">
                        {pages.map((page) => {
                            const current = url.startsWith(page.href);

                            return (
                                <li key={page.href}>
                                    <Link
                                        href={page.href}
                                        aria-current={current ? 'page' : undefined}
                                        className={cn(
                                            buttonVariants({ variant: current ? 'secondary' : 'ghost' }),
                                            'w-full justify-start',
                                        )}
                                    >
                                        {page.label}
                                    </Link>
                                </li>
                            );
                        })}
                    </ul>
                </nav>

                <section className="flex max-w-xl min-w-0 flex-1 flex-col gap-4">
                    <div>
                        <h2 className="text-lg font-semibold">{title}</h2>
                        <p className="text-sm text-muted-foreground">{description}</p>
                    </div>
                    {children}
                </section>
            </div>
        </AppLayout>
    );
}
