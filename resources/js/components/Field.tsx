import type { ReactNode } from 'react';

/** The look of a text input and of a select. */
export const CONTROL =
    'w-full rounded-md border border-line bg-surface px-3 py-2 text-ink outline-none focus:border-ink aria-invalid:border-red-500';

export function errorId(id: string, error: string | undefined): string | undefined {
    return error ? `${id}-error` : undefined;
}

interface Props {
    id: string;
    label: string;
    error?: string;
    children: ReactNode;
}

/** A label, a control and the control's error. The control takes `id` and `errorId`. */
export default function Field({ id, label, error, children }: Props) {
    return (
        <div className="flex flex-col gap-1.5 text-sm">
            <label htmlFor={id} className="font-medium">
                {label}
            </label>
            {children}
            {error && (
                <p id={errorId(id, error)} className="text-red-600 dark:text-red-400">
                    {error}
                </p>
            )}
        </div>
    );
}
