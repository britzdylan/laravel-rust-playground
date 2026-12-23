import type { ButtonHTMLAttributes } from 'react';

const VARIANTS = {
    primary: 'bg-ink text-page hover:opacity-90',
    secondary: 'border border-line bg-surface text-ink hover:bg-ink/5',
    danger: 'bg-red-600 text-white hover:bg-red-700',
};

interface Props extends ButtonHTMLAttributes<HTMLButtonElement> {
    variant?: keyof typeof VARIANTS;
    processing?: boolean;
}

export default function Button({
    variant = 'primary',
    processing = false,
    type = 'button',
    disabled,
    className = '',
    ...button
}: Props) {
    return (
        <button
            type={type}
            disabled={disabled || processing}
            className={`rounded-md px-4 py-2 text-sm font-medium disabled:opacity-50 ${VARIANTS[variant]} ${className}`}
            {...button}
        />
    );
}
