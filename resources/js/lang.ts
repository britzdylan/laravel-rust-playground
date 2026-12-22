import { usePage } from '@inertiajs/react';

import type english from '../lang/en.json';
import type { SharedProps } from './types';

export type TranslationKey = keyof typeof english;

type Params = Record<string, string | number>;

function fill(text: string, params: Params): string {
    return text.replace(/:([a-z][A-Za-z0-9_]*)/g, (placeholder, name: string) => String(params[name] ?? placeholder));
}

export function useTranslation() {
    const { locale, translations } = usePage<SharedProps>().props;

    function t(key: TranslationKey, params: Params = {}): string {
        const message = translations?.[key];

        return typeof message === 'string' ? fill(message, params) : key;
    }

    function number(value: number): string {
        return new Intl.NumberFormat(locale).format(value);
    }

    /** The plural form for `count`. The text gets `:count` without a parameter for it. */
    function tc(key: TranslationKey, count: number, params: Params = {}): string {
        const forms = translations?.[key];

        if (typeof forms !== 'object') {
            return key;
        }

        const form = forms[new Intl.PluralRules(locale).select(count)] ?? forms.other ?? key;

        return fill(form, { ...params, count: number(count) });
    }

    /** The calendar date in UTC, the same as in emails. */
    function date(value: string | Date): string {
        return new Intl.DateTimeFormat(locale, { dateStyle: 'long', timeZone: 'UTC' }).format(new Date(value));
    }

    return { locale, t, tc, number, date };
}
