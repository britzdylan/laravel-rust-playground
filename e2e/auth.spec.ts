import { expect, test, type Locator, type Page } from '@playwright/test';

import { emailTo } from './mailbox';
import {
    PASSWORD,
    expectDashboard,
    expectFitsEachScreen,
    follow,
    newAddress,
    signOut,
    signUp,
    verify,
} from './support';

const NEW_PASSWORD = 'Changed456';

const emailField = (page: Page) => page.getByLabel('Email');
const passwordField = (page: Page) => page.getByLabel('Password', { exact: true });

async function signIn(page: Page, email: string, password: string): Promise<void> {
    await page.goto('/login');
    await emailField(page).fill(email);
    await passwordField(page).fill(password);
    await page.getByRole('button', { name: 'Log in' }).click();
    await expectDashboard(page);
}

/** Press `Enter`, and give the fields that the sign-in form sends. */
async function sendSignIn(page: Page): Promise<Record<string, unknown>> {
    const sent = page.waitForRequest(
        (request) => request.method() === 'POST' && new URL(request.url()).pathname === '/login',
    );
    await page.keyboard.press('Enter');

    return (await sent).postDataJSON() as Record<string, unknown>;
}

/** The control is marked and described by the error, and the error stands under it. */
async function expectFieldError(page: Page, control: Locator, message: string): Promise<void> {
    const error = page.getByText(message, { exact: true });

    await expect(control).toHaveAttribute('aria-invalid', 'true');
    await expect(control).toHaveAccessibleDescription(message);
    await expect(error).toBeVisible();

    const above = (await control.boundingBox())!;
    expect((await error.boundingBox())!.y).toBeGreaterThanOrEqual(above.y + above.height);
}

test('US1 a visitor can sign up, verify, sign in and reset the password', async ({ page, request }) => {
    test.slow();
    const email = newAddress();

    await test.step('US1.1 sign up', () => signUp(page, email));

    await test.step('US1.3 the verification notice fits each screen', () => expectFitsEachScreen(page));

    await test.step('US1.1 verify the email address', () => verify(page, request, email));

    await test.step('US1.1 sign out', () => signOut(page));

    await test.step('US1.1 sign in', async () => {
        await signIn(page, email, PASSWORD);
        await signOut(page);
    });

    await test.step('US1.2 the keyboard goes through the sign-in form in order', async () => {
        await page.goto('/login');
        await expect(emailField(page)).toBeFocused();

        const remember = page.getByRole('checkbox', { name: 'Remember me' });
        const order = [
            passwordField(page),
            remember,
            page.getByRole('link', { name: 'Forgot password?' }),
            page.getByRole('button', { name: 'Log in' }),
        ];

        for (const next of order) {
            await page.keyboard.press('Tab');
            await expect(next).toBeFocused();
        }

        await expect(remember).not.toBeChecked();
        await page.getByText('Remember me', { exact: true }).click();
        await expect(remember).toBeChecked();
    });

    for (const remembered of [false, true]) {
        await test.step(`US1.2 sign in with the keyboard, "Remember me" ${remembered ? 'on' : 'off'}`, async () => {
            await page.goto('/login');
            await expect(emailField(page)).toBeFocused();
            await page.keyboard.type(email);
            await page.keyboard.press('Tab');
            await page.keyboard.type(PASSWORD);

            if (remembered) {
                const remember = page.getByRole('checkbox', { name: 'Remember me' });
                await page.keyboard.press('Tab');
                await page.keyboard.press('Space');
                await expect(remember).toBeChecked();
                await page.keyboard.press('Shift+Tab');
                await expect(passwordField(page)).toBeFocused();
            }

            const body = await sendSignIn(page);
            expect(body).toMatchObject({ email });

            if (remembered) {
                expect(body.remember).toBe('true');
            } else {
                expect(body).not.toHaveProperty('remember');
            }

            await expectDashboard(page);
            await signOut(page);
        });
    }

    await test.step('US1.5 a wrong password', async () => {
        await page.goto('/login');
        await emailField(page).fill(email);
        await passwordField(page).fill('Wrong12345');
        await page.getByRole('button', { name: 'Log in' }).click();

        await expectFieldError(page, emailField(page), 'These credentials do not match our records.');
        await expect(page).toHaveURL('/login');
        await expect(passwordField(page)).toHaveValue('');

        await page.goto('/dashboard');
        await expect(page).toHaveURL('/login');
    });

    await test.step('US1.6 sign up with a taken email and two different passwords', async () => {
        const confirmation = page.getByLabel('Confirm password');
        await page.goto('/register');
        await page.getByLabel('First name').fill('Ada');
        await page.getByLabel('Last name').fill('Lovelace');
        await emailField(page).fill(email);
        await passwordField(page).fill(PASSWORD);
        await confirmation.fill('Different123');
        await page.getByRole('button', { name: 'Create account' }).click();

        await expectFieldError(
            page,
            emailField(page),
            'The :attribute has already been taken.'.replace(':attribute', 'email'),
        );
        await expectFieldError(
            page,
            passwordField(page),
            'The :attribute field confirmation does not match.'.replace(':attribute', 'password'),
        );
        await expect(page).toHaveURL('/register');
        await expect(passwordField(page)).toHaveValue('');
        await expect(confirmation).toHaveValue('');

        // A new account is signed in at once, so the visitor has none.
        await page.goto('/verify-email');
        await expect(page).toHaveURL('/login');
    });

    await test.step('US1.1 ask for a reset link', async () => {
        await page.goto('/login');
        await page.getByRole('link', { name: 'Forgot password?' }).click();
        // The sign-in page has an email field too, so wait until this page is here.
        await expect(page.getByRole('heading', { name: 'Forgot your password?' })).toBeVisible();
        await emailField(page).fill(email);
        await page.getByRole('button', { name: 'Send reset link' }).click();
        await expect(
            page.getByText("If that email has an account, we've sent it a password reset link."),
        ).toBeVisible();

        const message = await emailTo(request, email, 'Reset your password');
        await follow(page, message, 'Reset password');
        await expect(page.getByRole('heading', { name: 'Choose a new password' })).toBeVisible();
    });

    await test.step('US1.3 the form of a working reset link fits each screen', () => expectFitsEachScreen(page));

    await test.step('US1.1 set a new password', async () => {
        await page.getByLabel('New password').fill(NEW_PASSWORD);
        await page.getByLabel('Confirm password').fill(NEW_PASSWORD);
        await page.getByRole('button', { name: 'Reset password' }).click();
        await expect(page).toHaveURL('/login');
        await expect(page.getByRole('status').filter({ hasText: 'Your password has been reset.' })).toHaveCount(1);
    });

    await test.step('US1.1 sign in with the new password', () => signIn(page, email, NEW_PASSWORD));
});
