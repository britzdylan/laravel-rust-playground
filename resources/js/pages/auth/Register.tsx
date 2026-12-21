import { Form, Link } from '@inertiajs/react';

import TextField, { SubmitButton } from '../../components/TextField';
import AuthLayout from '../../layouts/AuthLayout';

export default function Register() {
    return (
        <AuthLayout title="Create an account" description="We'll email you a link to verify your address.">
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
                                label="First name"
                                name="first_name"
                                autoComplete="given-name"
                                required
                                autoFocus
                                error={errors.first_name}
                            />
                            <TextField
                                label="Last name"
                                name="last_name"
                                autoComplete="family-name"
                                required
                                error={errors.last_name}
                            />
                        </div>
                        <TextField
                            label="Email"
                            name="email"
                            type="email"
                            autoComplete="username"
                            required
                            error={errors.email}
                        />
                        <TextField
                            label="Password"
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            required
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
                        <p className="text-xs text-[#706f6c] dark:text-[#A1A09A]">
                            At least 8 characters, with upper and lowercase letters and a number.
                        </p>

                        <SubmitButton processing={processing}>Create account</SubmitButton>
                    </>
                )}
            </Form>

            <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">
                Already have an account?{' '}
                <Link
                    href="/login"
                    className="font-medium text-[#1b1b18] underline underline-offset-4 dark:text-[#EDEDEC]"
                >
                    Log in
                </Link>
            </p>
        </AuthLayout>
    );
}
