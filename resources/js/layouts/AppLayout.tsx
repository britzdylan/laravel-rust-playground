import { Link, usePage } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';

import { CloseIcon, MenuIcon } from '../components/icons';
import Toast from '../components/Toast';
import { useModal } from '../components/useModal';
import UserMenu from '../components/UserMenu';
import { useTranslation } from '../lang';
import type { SharedProps } from '../types';

function Navigation() {
    const { url } = usePage();
    const { t } = useTranslation();
    const links = [
        { href: '/dashboard', label: t('dashboard.title') },
        { href: '/settings', label: t('layout.settings') },
    ];

    return (
        <nav aria-label={t('layout.main_navigation')}>
            <ul className="flex flex-col gap-1 text-sm">
                {links.map((link) => (
                    <li key={link.href}>
                        <Link
                            href={link.href}
                            aria-current={url.startsWith(link.href) ? 'page' : undefined}
                            className="block rounded-md px-3 py-2 hover:bg-ink/5 aria-[current=page]:bg-ink/8 aria-[current=page]:font-medium"
                        >
                            {link.label}
                        </Link>
                    </li>
                ))}
            </ul>
        </nav>
    );
}

/** The navigation on a narrow screen. */
function MobileMenu({ open, onClose }: { open: boolean; onClose: () => void }) {
    const { name } = usePage<SharedProps>().props;
    const { t } = useTranslation();
    const dialog = useModal(open);

    return (
        <dialog
            ref={dialog}
            onClose={onClose}
            // A click on the backdrop has the dialog itself as its target.
            onClick={(event) => event.target === event.currentTarget && onClose()}
            aria-label={name}
            className="m-0 h-dvh max-h-none w-64 border-r border-line bg-surface text-ink backdrop:bg-black/50"
        >
            <div className="flex h-full flex-col gap-4 p-4">
                <div className="flex items-center justify-between gap-2">
                    <span className="truncate px-3 font-semibold">{name}</span>
                    <button
                        type="button"
                        onClick={onClose}
                        aria-label={t('layout.close_menu')}
                        className="rounded-md p-1"
                    >
                        <CloseIcon />
                    </button>
                </div>
                <Navigation />
            </div>
        </dialog>
    );
}

interface Props {
    title: string;
    children: ReactNode;
}

/** The layout of each page behind sign-in. */
export default function AppLayout({ title, children }: Props) {
    const { name } = usePage<SharedProps>().props;
    const { t } = useTranslation();
    const [menuOpen, setMenuOpen] = useState(false);

    return (
        <div className="min-h-screen bg-page text-ink md:pl-60">
            <a
                href="#content"
                className="sr-only focus:not-sr-only focus:fixed focus:top-2 focus:left-2 focus:z-20 focus:rounded-md focus:bg-ink focus:px-3 focus:py-2 focus:text-page"
            >
                {t('layout.skip_to_content')}
            </a>

            <aside className="fixed inset-y-0 left-0 hidden w-60 flex-col gap-4 border-r border-line bg-surface p-4 md:flex">
                <span className="truncate px-3 py-1 font-semibold">{name}</span>
                <Navigation />
            </aside>
            <MobileMenu open={menuOpen} onClose={() => setMenuOpen(false)} />

            <header className="sticky top-0 z-10 flex h-14 items-center gap-3 border-b border-line bg-page px-4 md:px-8">
                <button
                    type="button"
                    onClick={() => setMenuOpen(true)}
                    aria-label={t('layout.open_menu')}
                    className="-ml-1 rounded-md p-1 md:hidden"
                >
                    <MenuIcon />
                </button>
                <h1 className="min-w-0 flex-1 truncate font-semibold">{title}</h1>
                <UserMenu />
            </header>

            <main id="content" tabIndex={-1} className="flex max-w-4xl flex-col gap-4 px-4 py-6 md:px-8">
                {children}
            </main>

            <Toast />
        </div>
    );
}
