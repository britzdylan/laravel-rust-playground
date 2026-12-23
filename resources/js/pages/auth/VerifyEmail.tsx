import { Form, Link } from '@inertiajs/react';

import { Button } from '../../components/ui/button';
import { useTranslation } from '../../lang';
import AuthLayout from '../../layouts/AuthLayout';

interface Props {
    email: string;
}

export default function VerifyEmail({ email }: Props) {
    const { t } = useTranslation();

    return (
        <AuthLayout
            title={t('Check your inbox')}
            description={t('We sent a verification link to :email. Open it to finish setting up your account.', {
                email,
            })}
        >
            <Form action="/verify-email" method="post" className="flex flex-col">
                {({ processing }) => (
                    <Button type="submit" disabled={processing}>
                        {t('Resend verification email')}
                    </Button>
                )}
            </Form>

            <Link href="/logout" method="post" as="button" className="text-left text-sm underline underline-offset-4">
                {t('Log out')}
            </Link>
        </AuthLayout>
    );
}
