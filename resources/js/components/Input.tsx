import { useId, type ComponentProps } from 'react';

import { Field, FieldError, FieldLabel } from './ui/field';
import { Input as Control } from './ui/input';

interface Props extends ComponentProps<'input'> {
    label: string;
    name: string;
    error?: string;
}

export default function Input({ label, error, ...input }: Props) {
    const id = useId();
    const errorId = error ? `${id}-error` : undefined;

    return (
        <Field data-invalid={error ? true : undefined}>
            <FieldLabel htmlFor={id}>{label}</FieldLabel>
            <Control id={id} aria-invalid={error ? true : undefined} aria-describedby={errorId} {...input} />
            {error && <FieldError id={errorId}>{error}</FieldError>}
        </Field>
    );
}
