import { useId, type InputHTMLAttributes } from 'react';

import Field, { CONTROL, errorId } from './Field';

interface Props extends InputHTMLAttributes<HTMLInputElement> {
    label: string;
    name: string;
    error?: string;
}

export default function Input({ label, error, ...input }: Props) {
    const id = useId();

    return (
        <Field id={id} label={label} error={error}>
            <input
                id={id}
                aria-invalid={error ? true : undefined}
                aria-describedby={errorId(id, error)}
                className={CONTROL}
                {...input}
            />
        </Field>
    );
}
