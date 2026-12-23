import { Link, usePage } from '@inertiajs/react';
import { useId } from 'react';

import { useTranslation } from '../lang';
import type { SharedProps } from '../types';

const ITEM = 'block w-full rounded-md px-3 py-2 text-left hover:bg-ink/5';

export default function UserMenu() {
    const { auth } = usePage<SharedProps>().props;
    const { t } = useTranslation();
    const id = useId();

    if (!auth.user) {
        return null;
    }

    const { first_name, last_name, email } = auth.user;

    return (
        <>
            <button
                type="button"
                popoverTarget={id}
                className="flex items-center gap-2 rounded-full p-0.5 text-sm sm:pr-3"
            >
                <span className="sr-only">{t('layout.account_menu')}</span>
                <span
                    aria-hidden
                    className="grid size-8 place-items-center rounded-full bg-ink text-xs font-medium text-page uppercase"
                >
                    {first_name.charAt(0)}
                    {last_name.charAt(0)}
                </span>
                <span className="hidden max-w-40 truncate sm:inline">{first_name}</span>
            </button>

            {/* The browser closes a popover on Esc and on a click outside it. */}
            <div
                id={id}
                popover="auto"
                className="inset-auto top-14 right-4 m-0 w-64 rounded-lg border border-line bg-surface p-1 text-sm text-ink shadow-lg"
            >
                <div className="mb-1 border-b border-line px-3 py-2">
                    <p className="truncate font-medium">
                        {first_name} {last_name}
                    </p>
                    <p className="truncate text-muted">{email}</p>
                </div>
                <Link href="/settings" className={ITEM}>
                    {t('layout.settings')}
                </Link>
                <Link href="/logout" method="post" as="button" className={ITEM}>
                    {t('auth.logout')}
                </Link>
            </div>
        </>
    );
}
