import { Form, Link } from '@inertiajs/react';

import Input from '../../components/Input';
import { Button } from '../../components/ui/button';
import { useTranslation } from '../../lang';
import AuthLayout from '../../layouts/AuthLayout';

export default function ForgotPassword() {
    const { t } = useTranslation();

    return (
        <AuthLayout
            title={t('Forgot your password?')}
            description={t("Enter your email and we'll send you a reset link.")}
        >
            <Form action="/forgot-password" method="post" className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <Input
                            label={t('Email')}
                            name="email"
                            type="email"
                            autoComplete="username"
                            required
                            autoFocus
                            error={errors.email}
                        />

                        <Button type="submit" disabled={processing}>
                            {t('Send reset link')}
                        </Button>
                    </>
                )}
            </Form>

            <Link href="/login" className="text-sm underline underline-offset-4">
                {t('Back to log in')}
            </Link>
        </AuthLayout>
    );
}
