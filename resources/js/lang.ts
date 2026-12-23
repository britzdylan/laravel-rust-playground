import { usePage } from '@inertiajs/react';

import type english from '../lang/en.json';
import type { SharedProps, Translations } from './types';

export type TranslationKey = keyof typeof english;

type Params = Record<string, string | number>;

function fill(text: string, params: Params): string {
    return text.replace(/:([a-z][A-Za-z0-9_]*)/g, (placeholder, name: string) => String(params[name] ?? placeholder));
}

function lookup(translations: Translations | undefined, key: string): string | Translations | undefined {
    return key
        .split('.')
        .reduce<string | Translations | undefined>(
            (node, part) => (typeof node === 'object' ? node[part] : undefined),
            translations,
        );
}

export function useTranslation() {
    const { locale, translations } = usePage<SharedProps>().props;

    function t(key: TranslationKey, params: Params = {}): string {
        const message = lookup(translations, key);

        return typeof message === 'string' ? fill(message, params) : key;
    }

    /** The text of a `message` code from the API, such as `E_INVALID_TOKEN`. */
    function codeText(code: string): string {
        const message = lookup(translations, `codes.${code}`);

        return typeof message === 'string' ? message : code;
    }

    function number(value: number): string {
        return new Intl.NumberFormat(locale).format(value);
    }

    /** The plural form for `count`. The text gets `:count` without a parameter for it. */
    function tc(key: TranslationKey, count: number, params: Params = {}): string {
        const forms = lookup(translations, key);

        if (typeof forms !== 'object') {
            return key;
        }

        // A plural text from the fallback language names that language, and follows its plural rules.
        const written = typeof forms['@locale'] === 'string' ? forms['@locale'] : locale;
        const form = forms[`=${count}`] ?? forms[new Intl.PluralRules(written).select(count)] ?? forms.other;

        return typeof form === 'string' ? fill(form, { ...params, count: number(count) }) : key;
    }

    /** The calendar date in UTC, the same as in emails. */
    function date(value: string | Date): string {
        return new Intl.DateTimeFormat(locale, { dateStyle: 'long', timeZone: 'UTC' }).format(new Date(value));
    }

    return { locale, t, tc, codeText, number, date };
}
