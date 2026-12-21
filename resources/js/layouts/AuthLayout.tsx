import { Head, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import type { SharedProps } from '../types';

interface Props {
    title: string;
    description?: string;
    children: ReactNode;
}

export default function AuthLayout({ title, description, children }: Props) {
    const { name, status } = usePage<SharedProps>().props;

    return (
        <>
            <Head title={title} />

            <div className="flex min-h-screen flex-col items-center justify-center bg-[#FDFDFC] px-6 py-12 text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
                <main className="flex w-full max-w-sm flex-col gap-6">
                    <div className="flex flex-col gap-1">
                        <p className="text-sm font-medium text-[#706f6c] dark:text-[#A1A09A]">{name}</p>
                        <h1 className="text-2xl font-semibold">{title}</h1>
                        {description && <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">{description}</p>}
                    </div>

                    {status && (
                        <div
                            role="status"
                            className="rounded-md border border-green-600/20 bg-green-50 px-3 py-2 text-sm text-green-800 dark:bg-green-950 dark:text-green-200"
                        >
                            {status}
                        </div>
                    )}

                    {children}
                </main>
            </div>
        </>
    );
}
