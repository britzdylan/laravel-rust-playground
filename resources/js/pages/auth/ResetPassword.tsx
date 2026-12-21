import { Form, Link } from '@inertiajs/react';

import TextField, { SubmitButton } from '../../components/TextField';
import AuthLayout from '../../layouts/AuthLayout';

interface Props {
    token: string;
    email: string;
    valid: boolean;
}

export default function ResetPassword({ token, email, valid }: Props) {
    if (!valid) {
        return (
            <AuthLayout
                title="This link has expired"
                description="Reset links work once and expire after an hour. Request a new one to continue."
            >
                <Link href="/forgot-password" className="text-sm underline underline-offset-4">
                    Request a new link
                </Link>
            </AuthLayout>
        );
    }

    return (
        <AuthLayout title="Choose a new password" description="You'll be signed out on every device.">
            <Form
                action="/reset-password"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="flex flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <input type="hidden" name="token" value={token} />
                        <TextField
                            label="Email"
                            name="email"
                            type="email"
                            autoComplete="username"
                            defaultValue={email}
                            readOnly
                            error={errors.email}
                        />
                        <TextField
                            label="New password"
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            required
                            autoFocus
                            error={errors.password}
                        />
                        <TextField
                            label="Confirm password"
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                            required
                            error={errors.password_confirmation}
                        />

                        <SubmitButton processing={processing}>Reset password</SubmitButton>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
