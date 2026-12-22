import { Form, Link } from '@inertiajs/react';

import TextField, { SubmitButton } from '../../components/TextField';
import { useTranslation } from '../../lang';
import AuthLayout from '../../layouts/AuthLayout';

export default function Login() {
    const { t } = useTranslation();

    return (
        <AuthLayout title={t('auth.login.title')} description={t('auth.login.description')}>
            <Form action="/login" method="post" resetOnError={['password']} className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <TextField
                            label={t('auth.fields.email')}
                            name="email"
                            type="email"
                            autoComplete="username"
                            required
                            autoFocus
                            error={errors.email}
                        />
                        <TextField
                            label={t('auth.fields.password')}
                            name="password"
                            type="password"
                            autoComplete="current-password"
                            required
                            error={errors.password}
                        />

                        <div className="flex items-center justify-between text-sm">
                            <label className="flex items-center gap-2">
                                <input type="checkbox" name="remember" value="true" />
                                {t('auth.login.remember')}
                            </label>
                            <Link href="/forgot-password" className="underline underline-offset-4">
                                {t('auth.login.forgot_password')}
                            </Link>
                        </div>

                        <SubmitButton processing={processing}>{t('auth.login.submit')}</SubmitButton>
                    </>
                )}
            </Form>

            <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">
                {t('auth.login.no_account')}{' '}
                <Link
                    href="/register"
                    className="font-medium text-[#1b1b18] underline underline-offset-4 dark:text-[#EDEDEC]"
                >
                    {t('auth.login.sign_up')}
                </Link>
            </p>
        </AuthLayout>
    );
}
