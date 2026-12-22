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

export interface SharedProps {
    name: string;
    auth: { user: User | null };
    status: string | null;
    locale: string;
    translations: Record<string, string | Record<string, string>>;
    [key: string]: unknown;
}
