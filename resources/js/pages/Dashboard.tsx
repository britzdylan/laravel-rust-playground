import { Head, Link, usePage } from '@inertiajs/react';

import type { SharedProps } from '../types';

export default function Dashboard() {
    const { auth, status } = usePage<SharedProps>().props;

    return (
        <>
            <Head title="Dashboard" />

            <div className="min-h-screen bg-[#FDFDFC] text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
                <header className="flex items-center justify-between border-b border-[#e3e3e0] px-6 py-4 dark:border-[#3E3E3A]">
                    <span className="font-medium">Dashboard</span>
                    <Link href="/logout" method="post" as="button" className="text-sm underline underline-offset-4">
                        Log out
                    </Link>
                </header>

                <main className="flex flex-col gap-4 px-6 py-8">
                    {status && (
                        <div role="status" className="text-sm text-green-700 dark:text-green-300">
                            {status}
                        </div>
                    )}
                    <h1 className="text-2xl font-semibold">Hello, {auth.user?.first_name}</h1>
                    <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">
                        You're signed in as {auth.user?.email}.
                    </p>
                </main>
            </div>
        </>
    );
}
