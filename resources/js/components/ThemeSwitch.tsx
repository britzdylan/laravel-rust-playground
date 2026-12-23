import { useTranslation } from '../lang';
import { setTheme, useTheme, type Theme } from '../theme';

export default function ThemeSwitch() {
    const { t } = useTranslation();
    const theme = useTheme();
    const options: [Theme, string][] = [
        ['light', t('settings.appearance.light')],
        ['dark', t('settings.appearance.dark')],
        ['system', t('settings.appearance.system')],
    ];

    return (
        <fieldset className="text-sm">
            <legend className="mb-1.5 font-medium">{t('settings.appearance.theme')}</legend>
            <div className="inline-flex rounded-md border border-line bg-surface p-1">
                {options.map(([value, label]) => (
                    <label
                        key={value}
                        className="cursor-pointer rounded px-3 py-1.5 has-checked:bg-ink has-checked:text-page has-focus-visible:outline-2 has-focus-visible:outline-offset-2"
                    >
                        <input
                            type="radio"
                            name="theme"
                            value={value}
                            checked={theme === value}
                            onChange={() => setTheme(value)}
                            className="sr-only"
                        />
                        {label}
                    </label>
                ))}
            </div>
        </fieldset>
    );
}
