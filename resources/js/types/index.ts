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

/** A dotted key such as `auth.login.title` is a path through these objects. */
export interface Translations {
    [key: string]: string | Translations;
}

export interface SharedProps {
    name: string;
    auth: { user: User | null };
    status: string | null;
    locale: string;
    dir: 'ltr' | 'rtl';
    translations: Translations;
    [key: string]: unknown;
}
