import { Link, usePage } from '@inertiajs/react';
import { XIcon } from 'lucide-react';
import type { ReactNode } from 'react';

import { Button } from '../components/ui/button';
import {
    Sidebar,
    SidebarContent,
    SidebarGroup,
    SidebarHeader,
    SidebarInset,
    SidebarMenu,
    SidebarMenuButton,
    SidebarMenuItem,
    SidebarProvider,
    SidebarTrigger,
    useSidebar,
} from '../components/ui/sidebar';
import { ToastList, ToastPortal, ToastViewport } from '../components/ui/toast';
import UserMenu from '../components/UserMenu';
import { useTranslation } from '../lang';
import type { SharedProps } from '../types';

function Navigation() {
    const { url } = usePage();
    const { t } = useTranslation();
    const { setOpenMobile } = useSidebar();
    const links = [
        { href: '/dashboard', label: t('dashboard.title') },
        { href: '/settings', label: t('layout.settings') },
    ];

    return (
        <nav aria-label={t('layout.main_navigation')}>
            <SidebarMenu className="gap-1">
                {links.map((link) => {
                    const current = url.startsWith(link.href);

                    return (
                        <SidebarMenuItem key={link.href}>
                            <SidebarMenuButton
                                isActive={current}
                                render={
                                    <Link
                                        href={link.href}
                                        aria-current={current ? 'page' : undefined}
                                        onClick={() => setOpenMobile(false)}
                                    />
                                }
                            >
                                <span>{link.label}</span>
                            </SidebarMenuButton>
                        </SidebarMenuItem>
                    );
                })}
            </SidebarMenu>
        </nav>
    );
}

/** A column on a wide screen, and a sheet on a narrow one. */
function AppSidebar() {
    const { name } = usePage<SharedProps>().props;
    const { t } = useTranslation();
    const { isMobile, setOpenMobile } = useSidebar();

    return (
        <Sidebar>
            <SidebarHeader className="flex-row items-center justify-between">
                <span className="truncate px-2 py-1 font-semibold">{name}</span>
                {isMobile && (
                    <Button
                        variant="ghost"
                        size="icon-sm"
                        aria-label={t('layout.close_menu')}
                        onClick={() => setOpenMobile(false)}
                    >
                        <XIcon />
                    </Button>
                )}
            </SidebarHeader>
            <SidebarContent>
                <SidebarGroup>
                    <Navigation />
                </SidebarGroup>
            </SidebarContent>
        </Sidebar>
    );
}

interface Props {
    title: string;
    children: ReactNode;
}

/** The layout of each page behind sign-in. */
export default function AppLayout({ title, children }: Props) {
    const { t } = useTranslation();

    return (
        <SidebarProvider>
            <a
                href="#content"
                className="sr-only focus:not-sr-only focus:fixed focus:top-2 focus:left-2 focus:z-20 focus:rounded-md focus:bg-primary focus:px-3 focus:py-2 focus:text-primary-foreground"
            >
                {t('layout.skip_to_content')}
            </a>

            <AppSidebar />

            <SidebarInset className="min-w-0">
                <header className="sticky top-0 z-10 flex h-14 shrink-0 items-center gap-3 border-b bg-background px-4 md:px-8">
                    <SidebarTrigger className="-ml-1 md:hidden" />
                    <h1 className="min-w-0 flex-1 truncate font-semibold">{title}</h1>
                    <UserMenu />
                </header>

                <div id="content" tabIndex={-1} className="flex max-w-4xl flex-col gap-4 px-4 py-6 md:px-8">
                    {children}
                </div>
            </SidebarInset>

            <ToastPortal>
                <ToastViewport>
                    <ToastList />
                </ToastViewport>
            </ToastPortal>
        </SidebarProvider>
    );
}
