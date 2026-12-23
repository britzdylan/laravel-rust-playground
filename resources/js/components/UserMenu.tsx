import { Link, router, usePage } from '@inertiajs/react';

import { useTranslation } from '../lang';
import type { SharedProps } from '../types';
import { Avatar, AvatarFallback } from './ui/avatar';
import { Button } from './ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from './ui/dropdown-menu';

export default function UserMenu() {
    const { auth } = usePage<SharedProps>().props;
    const { t } = useTranslation();

    if (!auth.user) {
        return null;
    }

    const { first_name, last_name, email } = auth.user;

    return (
        <DropdownMenu>
            <DropdownMenuTrigger render={<Button variant="ghost" />}>
                <span className="sr-only">{t('layout.account_menu')}</span>
                <Avatar size="sm" aria-hidden>
                    <AvatarFallback className="uppercase">
                        {first_name.charAt(0)}
                        {last_name.charAt(0)}
                    </AvatarFallback>
                </Avatar>
                <span className="hidden max-w-40 truncate sm:inline">{first_name}</span>
            </DropdownMenuTrigger>

            <DropdownMenuContent align="end" className="w-64">
                <DropdownMenuGroup>
                    <DropdownMenuLabel>
                        <p className="truncate text-sm text-foreground">
                            {first_name} {last_name}
                        </p>
                        <p className="truncate font-normal">{email}</p>
                    </DropdownMenuLabel>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuItem render={<Link href="/settings" />}>{t('layout.settings')}</DropdownMenuItem>
                <DropdownMenuItem onClick={() => router.post('/logout')}>{t('auth.logout')}</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    );
}
