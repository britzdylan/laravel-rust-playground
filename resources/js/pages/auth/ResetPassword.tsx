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
                title={t('This link has expired')}
                description={t('Reset links work once and expire after an hour. Request a new one to continue.')}
            >
                <Link href="/forgot-password" className="text-sm underline underline-offset-4">
                    {t('Request a new link')}
                </Link>
            </AuthLayout>
        );
    }

    return (
        <AuthLayout title={t('Choose a new password')} description={t("You'll be signed out on every device.")}>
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
                            label={t('Email')}
                            name="email"
                            type="email"
                            autoComplete="username"
                            defaultValue={email}
                            readOnly
                            error={errors.email}
                        />
                        <Input
                            label={t('New password')}
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            required
                            autoFocus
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

                        <Button type="submit" disabled={processing}>
                            {t('Reset password')}
                        </Button>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
