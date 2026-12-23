import { Form, Link } from '@inertiajs/react';

import Checkbox from '../../components/Checkbox';
import Input from '../../components/Input';
import { Button } from '../../components/ui/button';
import { useTranslation } from '../../lang';
import AuthLayout from '../../layouts/AuthLayout';

export default function Login() {
    const { t } = useTranslation();

    return (
        <AuthLayout title={t('Log in')} description={t('Welcome back. Enter your email and password.')}>
            <Form action="/login" method="post" resetOnError={['password']} className="flex flex-col gap-4">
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
                        <Input
                            label={t('Password')}
                            name="password"
                            type="password"
                            autoComplete="current-password"
                            required
                            error={errors.password}
                        />

                        <div className="flex items-center justify-between text-sm">
                            <Checkbox label={t('Remember me')} name="remember" value="true" />
                            <Link href="/forgot-password" className="underline underline-offset-4">
                                {t('Forgot password?')}
                            </Link>
                        </div>

                        <Button type="submit" disabled={processing}>
                            {t('Log in')}
                        </Button>
                    </>
                )}
            </Form>

            <p className="text-sm text-muted-foreground">
                {t('No account yet?')}{' '}
                <Link href="/register" className="font-medium text-foreground underline underline-offset-4">
                    {t('Sign up')}
                </Link>
            </p>
        </AuthLayout>
    );
}
