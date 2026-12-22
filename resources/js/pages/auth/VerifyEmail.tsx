import { Form, Link } from '@inertiajs/react';

import { SubmitButton } from '../../components/TextField';
import { useTranslation } from '../../lang';
import AuthLayout from '../../layouts/AuthLayout';

interface Props {
    email: string;
}

export default function VerifyEmail({ email }: Props) {
    const { t } = useTranslation();

    return (
        <AuthLayout title={t('auth.verify_email.title')} description={t('auth.verify_email.description', { email })}>
            <Form action="/verify-email" method="post" className="flex flex-col">
                {({ processing }) => (
                    <SubmitButton processing={processing}>{t('auth.verify_email.resend')}</SubmitButton>
                )}
            </Form>

            <Link href="/logout" method="post" as="button" className="text-left text-sm underline underline-offset-4">
                {t('auth.logout')}
            </Link>
        </AuthLayout>
    );
}
