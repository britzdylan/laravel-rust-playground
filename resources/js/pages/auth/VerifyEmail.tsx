import { Form, Link } from '@inertiajs/react';

import { SubmitButton } from '../../components/TextField';
import AuthLayout from '../../layouts/AuthLayout';

interface Props {
    email: string;
}

export default function VerifyEmail({ email }: Props) {
    return (
        <AuthLayout
            title="Check your inbox"
            description={`We sent a verification link to ${email}. Open it to finish setting up your account.`}
        >
            <Form action="/verify-email" method="post" className="flex flex-col">
                {({ processing }) => <SubmitButton processing={processing}>Resend verification email</SubmitButton>}
            </Form>

            <Link href="/logout" method="post" as="button" className="text-left text-sm underline underline-offset-4">
                Log out
            </Link>
        </AuthLayout>
    );
}
