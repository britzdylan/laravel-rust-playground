import { Form, Link } from '@inertiajs/react';

import TextField, { SubmitButton } from '../../components/TextField';
import AuthLayout from '../../layouts/AuthLayout';

export default function Login() {
    return (
        <AuthLayout title="Log in" description="Welcome back. Enter your email and password.">
            <Form action="/login" method="post" resetOnError={['password']} className="flex flex-col gap-4">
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
                        <TextField
                            label="Password"
                            name="password"
                            type="password"
                            autoComplete="current-password"
                            required
                            error={errors.password}
                        />

                        <div className="flex items-center justify-between text-sm">
                            <label className="flex items-center gap-2">
                                <input type="checkbox" name="remember" value="true" />
                                Remember me
                            </label>
                            <Link href="/forgot-password" className="underline underline-offset-4">
                                Forgot password?
                            </Link>
                        </div>

                        <SubmitButton processing={processing}>Log in</SubmitButton>
                    </>
                )}
            </Form>

            <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">
                No account yet?{' '}
                <Link
                    href="/register"
                    className="font-medium text-[#1b1b18] underline underline-offset-4 dark:text-[#EDEDEC]"
                >
                    Sign up
                </Link>
            </p>
        </AuthLayout>
    );
}
