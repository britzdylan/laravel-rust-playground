import { Form, Link } from '@inertiajs/react';

import Input from '../../components/Input';
import { Button } from '../../components/ui/button';
import { useTranslation } from '../../lang';
import AuthLayout from '../../layouts/AuthLayout';

export default function Register() {
    const { t } = useTranslation();

    return (
        <AuthLayout title={t('Create an account')} description={t("We'll email you a link to verify your address.")}>
            <Form
                action="/register"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="flex flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <div className="grid grid-cols-2 gap-3">
                            <Input
                                label={t('First name')}
                                name="first_name"
                                autoComplete="given-name"
                                required
                                autoFocus
                                error={errors.first_name}
                            />
                            <Input
                                label={t('Last name')}
                                name="last_name"
                                autoComplete="family-name"
                                required
                                error={errors.last_name}
                            />
                        </div>
                        <Input
                            label={t('Email')}
                            name="email"
                            type="email"
                            autoComplete="username"
                            required
                            error={errors.email}
                        />
                        <Input
                            label={t('Password')}
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            required
                            error={errors.password}
                        />
                        <Input
                            label={t('Confirm password')}
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                            required
                            error={errors.password_confirmation}
                        />
                        <p className="text-xs text-muted-foreground">
                            {t('At least 8 characters, with upper and lowercase letters and a number.')}
                        </p>

                        <Button type="submit" disabled={processing}>
                            {t('Create account')}
                        </Button>
                    </>
                )}
            </Form>

            <p className="text-sm text-muted-foreground">
                {t('Already have an account?')}{' '}
                <Link href="/login" className="font-medium text-foreground underline underline-offset-4">
                    {t('Log in')}
                </Link>
            </p>
        </AuthLayout>
    );
}
