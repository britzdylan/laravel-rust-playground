import { Form, Link } from '@inertiajs/react';

import TextField, { SubmitButton } from '../../components/TextField';
import { useTranslation } from '../../lang';
import AuthLayout from '../../layouts/AuthLayout';

export default function Register() {
    const { t } = useTranslation();

    return (
        <AuthLayout title={t('auth.register.title')} description={t('auth.register.description')}>
            <Form
                action="/register"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="flex flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <div className="grid grid-cols-2 gap-3">
                            <TextField
                                label={t('auth.fields.first_name')}
                                name="first_name"
                                autoComplete="given-name"
                                required
                                autoFocus
                                error={errors.first_name}
                            />
                            <TextField
                                label={t('auth.fields.last_name')}
                                name="last_name"
                                autoComplete="family-name"
                                required
                                error={errors.last_name}
                            />
                        </div>
                        <TextField
                            label={t('auth.fields.email')}
                            name="email"
                            type="email"
                            autoComplete="username"
                            required
                            error={errors.email}
                        />
                        <TextField
                            label={t('auth.fields.password')}
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            required
                            error={errors.password}
                        />
                        <TextField
                            label={t('auth.fields.password_confirmation')}
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                            required
                            error={errors.password_confirmation}
                        />
                        <p className="text-xs text-[#706f6c] dark:text-[#A1A09A]">{t('auth.register.password_hint')}</p>

                        <SubmitButton processing={processing}>{t('auth.register.submit')}</SubmitButton>
                    </>
                )}
            </Form>

            <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">
                {t('auth.register.have_account')}{' '}
                <Link
                    href="/login"
                    className="font-medium text-[#1b1b18] underline underline-offset-4 dark:text-[#EDEDEC]"
                >
                    {t('auth.register.log_in')}
                </Link>
            </p>
        </AuthLayout>
    );
}
