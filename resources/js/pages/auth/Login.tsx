import { Form, Link } from '@inertiajs/react';

import Checkbox from '../../components/Checkbox';
import Input from '../../components/Input';
import { Button } from '../../components/ui/button';
import { useTranslation } from '../../lang';
import AuthLayout from '../../layouts/AuthLayout';

export default function Login() {
    const { t } = useTranslation();

    return (
        <AuthLayout title={t('auth.login.title')} description={t('auth.login.description')}>
            <Form action="/login" method="post" resetOnError={['password']} className="flex flex-col gap-4">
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
                        <Input
                            label={t('auth.fields.password')}
                            name="password"
                            type="password"
                            autoComplete="current-password"
                            required
                            error={errors.password}
                        />

                        <div className="flex items-center justify-between text-sm">
                            <Checkbox label={t('auth.login.remember')} name="remember" value="true" />
                            <Link href="/forgot-password" className="underline underline-offset-4">
                                {t('auth.login.forgot_password')}
                            </Link>
                        </div>

                        <Button type="submit" disabled={processing}>
                            {t('auth.login.submit')}
                        </Button>
                    </>
                )}
            </Form>

            <p className="text-sm text-muted-foreground">
                {t('auth.login.no_account')}{' '}
                <Link href="/register" className="font-medium text-foreground underline underline-offset-4">
                    {t('auth.login.sign_up')}
                </Link>
            </p>
        </AuthLayout>
    );
}
