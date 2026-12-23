import type { InputHTMLAttributes } from 'react';

interface Props extends Omit<InputHTMLAttributes<HTMLInputElement>, 'type'> {
    label: string;
    name: string;
}

export default function Checkbox({ label, ...input }: Props) {
    return (
        <label className="flex items-center gap-2 text-sm">
            <input type="checkbox" className="size-4 accent-ink" {...input} />
            {label}
        </label>
    );
}
