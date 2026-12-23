import { useId, type ComponentProps } from 'react';

import { Checkbox as Control } from './ui/checkbox';
import { Field, FieldLabel } from './ui/field';

interface Props extends ComponentProps<typeof Control> {
    label: string;
    name: string;
}

export default function Checkbox({ label, ...checkbox }: Props) {
    const id = useId();

    return (
        <Field orientation="horizontal" className="w-auto">
            <Control id={id} {...checkbox} />
            <FieldLabel htmlFor={id}>{label}</FieldLabel>
        </Field>
    );
}
