import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { Alert, AlertDescription } from '../components/ui/alert';
import type { SharedProps } from '../types';

interface Props {
    title: string;
    description?: string;
    children: ReactNode;
}

export default function AuthLayout({ title, description, children }: Props) {
    const { name, status } = usePage<SharedProps>().props;

    return (
        <div className="flex min-h-screen flex-col items-center justify-center bg-background px-6 py-12 text-foreground">
            <main className="flex w-full max-w-sm flex-col gap-6">
                <div className="flex flex-col gap-1">
                    <p className="text-sm font-medium text-muted-foreground">{name}</p>
                    <h1 className="text-2xl font-semibold">{title}</h1>
                    {description && <p className="text-sm text-muted-foreground">{description}</p>}
                </div>

                {status && (
                    <Alert role="status">
                        <AlertDescription>{status}</AlertDescription>
                    </Alert>
                )}

                {children}
            </main>
        </div>
    );
}
