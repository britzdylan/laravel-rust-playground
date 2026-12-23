import { usePage } from '@inertiajs/react';

import type { SharedProps } from './types';

type Params = Record<string, string | number>;

function fill(text: string, params: Params): string {
    return text.replace(/:([a-z][A-Za-z0-9_]*)/g, (placeholder, name: string) => String(params[name] ?? placeholder));
}

export function useTranslation() {
    const { locale, translations, codes } = usePage<SharedProps>().props;

    /** The English text is the key. A text that the server does not share reads as written. */
    function t(text: string, params: Params = {}): string {
        return fill(translations[text] ?? text, params);
    }

    /** The text of a `message` code from the API, such as `E_INVALID_TOKEN`. */
    function codeText(code: string): string {
        return codes[code] ?? code;
    }

    function number(value: number): string {
        return new Intl.NumberFormat(locale.replace('_', '-')).format(value);
    }

    /** The calendar date in UTC, the same as in emails. */
    function date(value: string | Date): string {
        return new Intl.DateTimeFormat(locale.replace('_', '-'), { dateStyle: 'long', timeZone: 'UTC' }).format(
            new Date(value),
        );
    }

    return { locale, t, codeText, number, date };
}
