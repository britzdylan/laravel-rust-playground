import type { InputHTMLAttributes } from 'react';

interface Props extends InputHTMLAttributes<HTMLInputElement> {
    label: string;
    name: string;
    error?: string;
}

export default function TextField({ label, name, error, ...input }: Props) {
    return (
        <label className="flex flex-col gap-1.5 text-sm">
            <span className="font-medium">{label}</span>
            <input
                name={name}
                aria-invalid={error ? true : undefined}
                className="rounded-md border border-[#e3e3e0] bg-white px-3 py-2 outline-none focus:border-[#1b1b18] aria-invalid:border-red-500 dark:border-[#3E3E3A] dark:bg-[#161615] dark:focus:border-[#EDEDEC]"
                {...input}
            />
            {error && <span className="text-red-600 dark:text-red-400">{error}</span>}
        </label>
    );
}

export function SubmitButton({ processing, children }: { processing: boolean; children: string }) {
    return (
        <button
            type="submit"
            disabled={processing}
            className="rounded-md bg-[#1b1b18] px-4 py-2 text-sm font-medium text-white hover:bg-black disabled:opacity-50 dark:bg-[#EDEDEC] dark:text-[#1b1b18] dark:hover:bg-white"
        >
            {children}
        </button>
    );
}
