import * as React from 'react';
import { Link } from '@inertiajs/react';
import { cn } from 'cn';

import { Button, buttonVariants } from '@/components/ui/button';
import { ChevronLeftIcon, ChevronRightIcon, MoreHorizontalIcon } from 'lucide-react';
import { useTranslation } from '@/lang';

function Pagination({ className, ...props }: React.ComponentProps<'nav'>) {
    const { t } = useTranslation();

    return (
        <nav
            role="navigation"
            aria-label={t('ui.pagination.label')}
            data-slot="pagination"
            className={cn('mx-auto flex w-full justify-center', className)}
            {...props}
        />
    );
}

function PaginationContent({ className, ...props }: React.ComponentProps<'ul'>) {
    return <ul data-slot="pagination-content" className={cn('flex items-center gap-0.5', className)} {...props} />;
}

function PaginationItem({ ...props }: React.ComponentProps<'li'>) {
    return <li data-slot="pagination-item" {...props} />;
}

type PaginationLinkProps = {
    isActive?: boolean;
    /** An end without a URL, such as the next page of the last page, is not a link. */
    href: string | null;
} & Pick<React.ComponentProps<typeof Button>, 'size'> &
    Omit<React.ComponentProps<typeof Link>, 'href' | 'size'>;

function PaginationLink({ className, isActive, size = 'icon', href, children, ...props }: PaginationLinkProps) {
    const look = cn(buttonVariants({ variant: isActive ? 'outline' : 'ghost', size }), className);

    if (!href) {
        return (
            <span data-slot="pagination-link" className={cn(look, 'pointer-events-none opacity-50')}>
                {children}
            </span>
        );
    }

    // Not a `Button`: Base UI gives a link that it renders the role `button`.
    return (
        <Link
            href={href}
            aria-current={isActive ? 'page' : undefined}
            data-slot="pagination-link"
            data-active={isActive}
            className={look}
            {...props}
        >
            {children}
        </Link>
    );
}

function PaginationPrevious({
    className,
    text,
    ...props
}: React.ComponentProps<typeof PaginationLink> & { text?: string }) {
    const { t } = useTranslation();

    return (
        <PaginationLink
            aria-label={t('ui.pagination.go_to_previous')}
            size="default"
            className={cn('pl-1.5!', className)}
            {...props}
        >
            <ChevronLeftIcon data-icon="inline-start" />
            <span className="hidden sm:block">{text ?? t('ui.pagination.previous')}</span>
        </PaginationLink>
    );
}

function PaginationNext({
    className,
    text,
    ...props
}: React.ComponentProps<typeof PaginationLink> & { text?: string }) {
    const { t } = useTranslation();

    return (
        <PaginationLink
            aria-label={t('ui.pagination.go_to_next')}
            size="default"
            className={cn('pr-1.5!', className)}
            {...props}
        >
            <span className="hidden sm:block">{text ?? t('ui.pagination.next')}</span>
            <ChevronRightIcon data-icon="inline-end" />
        </PaginationLink>
    );
}

function PaginationEllipsis({ className, ...props }: React.ComponentProps<'span'>) {
    const { t } = useTranslation();

    return (
        <span
            aria-hidden
            data-slot="pagination-ellipsis"
            className={cn("flex size-8 items-center justify-center [&_svg:not([class*='size-'])]:size-4", className)}
            {...props}
        >
            <MoreHorizontalIcon />
            <span className="sr-only">{t('ui.pagination.more_pages')}</span>
        </span>
    );
}

export {
    Pagination,
    PaginationContent,
    PaginationEllipsis,
    PaginationItem,
    PaginationLink,
    PaginationNext,
    PaginationPrevious,
};
