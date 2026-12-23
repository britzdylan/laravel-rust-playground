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
        ['light', t('settings.appearance.light')],
        ['dark', t('settings.appearance.dark')],
        ['system', t('settings.appearance.system')],
    ];

    return (
        <FieldSet>
            <FieldLegend id={id} variant="label">
                {t('settings.appearance.theme')}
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
