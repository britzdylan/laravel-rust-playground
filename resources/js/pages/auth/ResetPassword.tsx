import { Form, Link } from '@inertiajs/react';

import Input from '../../components/Input';
import { Button } from '../../components/ui/button';
import { useTranslation } from '../../lang';
import AuthLayout from '../../layouts/AuthLayout';

interface Props {
    token: string;
    email: string;
    valid: boolean;
}

export default function ResetPassword({ token, email, valid }: Props) {
    const { t } = useTranslation();

    if (!valid) {
        return (
            <AuthLayout
                title={t('auth.reset_password.expired_title')}
                description={t('auth.reset_password.expired_description')}
            >
                <Link href="/forgot-password" className="text-sm underline underline-offset-4">
                    {t('auth.reset_password.request_new')}
                </Link>
            </AuthLayout>
        );
    }

    return (
        <AuthLayout title={t('auth.reset_password.title')} description={t('auth.reset_password.description')}>
            <Form
                action="/reset-password"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="flex flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <input type="hidden" name="token" value={token} />
                        <Input
                            label={t('auth.fields.email')}
                            name="email"
                            type="email"
                            autoComplete="username"
                            defaultValue={email}
                            readOnly
                            error={errors.email}
                        />
                        <Input
                            label={t('auth.fields.new_password')}
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            required
                            autoFocus
                            error={errors.password}
                        />
                        <Input
                            label={t('auth.fields.password_confirmation')}
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                            required
                            error={errors.password_confirmation}
                        />

                        <Button type="submit" disabled={processing}>
                            {t('auth.reset_password.submit')}
                        </Button>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
