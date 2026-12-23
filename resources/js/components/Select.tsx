import { useId, type SelectHTMLAttributes } from 'react';

import Field, { CONTROL, errorId } from './Field';

interface Props extends SelectHTMLAttributes<HTMLSelectElement> {
    label: string;
    name: string;
    options: { value: string; label: string }[];
    error?: string;
}

export default function Select({ label, options, error, ...select }: Props) {
    const id = useId();

    return (
        <Field id={id} label={label} error={error}>
            <select
                id={id}
                aria-invalid={error ? true : undefined}
                aria-describedby={errorId(id, error)}
                className={CONTROL}
                {...select}
            >
                {options.map((option) => (
                    <option key={option.value} value={option.value}>
                        {option.label}
                    </option>
                ))}
            </select>
        </Field>
    );
}
