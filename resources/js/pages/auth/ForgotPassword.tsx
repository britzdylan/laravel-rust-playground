import { Form, Link } from '@inertiajs/react';

import Input from '../../components/Input';
import { Button } from '../../components/ui/button';
import { useTranslation } from '../../lang';
import AuthLayout from '../../layouts/AuthLayout';

export default function ForgotPassword() {
    const { t } = useTranslation();

    return (
        <AuthLayout title={t('auth.forgot_password.title')} description={t('auth.forgot_password.description')}>
            <Form action="/forgot-password" method="post" className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <Input
                            label={t('auth.fields.email')}
                            name="email"
                            type="email"
                            autoComplete="username"
                            required
                            autoFocus
                            error={errors.email}
                        />

                        <Button type="submit" disabled={processing}>
                            {t('auth.forgot_password.submit')}
                        </Button>
                    </>
                )}
            </Form>

            <Link href="/login" className="text-sm underline underline-offset-4">
                {t('auth.forgot_password.back')}
            </Link>
        </AuthLayout>
    );
}
