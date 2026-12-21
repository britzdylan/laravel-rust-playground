import { Form, Link } from '@inertiajs/react';

import TextField, { SubmitButton } from '../../components/TextField';
import AuthLayout from '../../layouts/AuthLayout';

export default function ForgotPassword() {
    return (
        <AuthLayout title="Forgot your password?" description="Enter your email and we'll send you a reset link.">
            <Form action="/forgot-password" method="post" className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <TextField
                            label="Email"
                            name="email"
                            type="email"
                            autoComplete="username"
                            required
                            autoFocus
                            error={errors.email}
                        />

                        <SubmitButton processing={processing}>Send reset link</SubmitButton>
                    </>
                )}
            </Form>

            <Link href="/login" className="text-sm underline underline-offset-4">
                Back to log in
            </Link>
        </AuthLayout>
    );
}
