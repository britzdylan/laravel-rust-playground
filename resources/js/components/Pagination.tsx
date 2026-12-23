import { useTranslation } from '../lang';
import {
    PaginationContent,
    PaginationItem,
    PaginationNext,
    PaginationPrevious,
    Pagination as PaginationRoot,
} from './ui/pagination';

/** The names are those of the framework's paginator, so that a page can pass one as it is. */
interface Props {
    current_page: number;
    last_page?: number;
    prev_page_url: string | null;
    next_page_url: string | null;
}

export default function Pagination({ current_page, last_page, prev_page_url, next_page_url }: Props) {
    const { t, number } = useTranslation();

    if (!prev_page_url && !next_page_url) {
        return null;
    }

    const page = number(current_page);

    return (
        <PaginationRoot>
            <PaginationContent className="w-full justify-between gap-3">
                <PaginationItem>
                    <PaginationPrevious href={prev_page_url} preserveScroll />
                </PaginationItem>
                <PaginationItem className="text-sm text-muted-foreground">
                    {last_page
                        ? t('ui.pagination.page_of', { page, pages: number(last_page) })
                        : t('ui.pagination.page', { page })}
                </PaginationItem>
                <PaginationItem>
                    <PaginationNext href={next_page_url} preserveScroll />
                </PaginationItem>
            </PaginationContent>
        </PaginationRoot>
    );
}
