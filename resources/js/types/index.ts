export interface User {
    id: number;
    first_name: string;
    last_name: string;
    email: string;
    email_verified_at: string | null;
    locale: string | null;
    created_at: string;
    updated_at: string;
}

/** English text, with its translation in the language of the request. */
export type Translations = Record<string, string>;

export interface SharedProps {
    name: string;
    auth: { user: User | null };
    status: string | null;
    locale: string;
    dir: 'ltr' | 'rtl';
    translations: Translations;
    /** The text of each API `message` code. */
    codes: Translations;
    [key: string]: unknown;
}
