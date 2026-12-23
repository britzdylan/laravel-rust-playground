import { useId } from 'react';

import { useTranslation } from '../lang';
import { setTheme, useTheme, type Theme } from '../theme';
import { Field, FieldLabel, FieldLegend, FieldSet } from './ui/field';
import { RadioGroup, RadioGroupItem } from './ui/radio-group';

export default function ThemeSwitch() {
    const { t } = useTranslation();
    const theme = useTheme();
    const id = useId();
    const options: [Theme, string][] = [
        ['light', t('Light')],
        ['dark', t('Dark')],
        ['system', t('System')],
    ];

    return (
        <FieldSet>
            <FieldLegend id={id} variant="label">
                {t('Theme')}
            </FieldLegend>
            <RadioGroup aria-labelledby={id} value={theme} onValueChange={(value) => setTheme(value as Theme)}>
                {options.map(([value, label]) => (
                    <Field key={value} orientation="horizontal">
                        <RadioGroupItem id={`${id}-${value}`} value={value} />
                        <FieldLabel htmlFor={`${id}-${value}`}>{label}</FieldLabel>
                    </Field>
                ))}
            </RadioGroup>
        </FieldSet>
    );
}
