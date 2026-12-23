import { Link } from '@inertiajs/react';

import { useTranslation } from '../lang';

/** The names are those of the framework's paginator, so that a page can pass one as it is. */
interface Props {
    current_page: number;
    last_page?: number;
    prev_page_url: string | null;
    next_page_url: string | null;
}

function PageLink({ href, children }: { href: string | null; children: string }) {
    const look = 'rounded-md border border-line bg-surface px-3 py-1.5';

    if (!href) {
        return <span className={`${look} text-muted opacity-50`}>{children}</span>;
    }

    return (
        <Link href={href} preserveScroll className={look}>
            {children}
        </Link>
    );
}

export default function Pagination({ current_page, last_page, prev_page_url, next_page_url }: Props) {
    const { t, number } = useTranslation();

    if (!prev_page_url && !next_page_url) {
        return null;
    }

    const page = number(current_page);

    return (
        <nav aria-label={t('ui.pagination.label')} className="flex items-center justify-between gap-3 text-sm">
            <PageLink href={prev_page_url}>{t('ui.pagination.previous')}</PageLink>
            <span className="text-muted">
                {last_page
                    ? t('ui.pagination.page_of', { page, pages: number(last_page) })
                    : t('ui.pagination.page', { page })}
            </span>
            <PageLink href={next_page_url}>{t('ui.pagination.next')}</PageLink>
        </nav>
    );
}
