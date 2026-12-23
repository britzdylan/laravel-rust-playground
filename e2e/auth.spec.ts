import { randomUUID } from 'node:crypto';

import { expect, test, type Page } from '@playwright/test';

import { emailTo } from './mailbox';

const PASSWORD = 'Secret123';
const NEW_PASSWORD = 'Changed456';

/** Open the link behind the button of an email. */
async function follow(page: Page, email: string, button: string): Promise<void> {
    await page.setContent(email);
    const href = await page.getByRole('link', { name: button }).getAttribute('href');
    await page.goto(href!);
}

async function expectDashboard(page: Page): Promise<void> {
    await expect(page).toHaveURL('/dashboard');
    await expect(page.getByRole('heading', { name: 'Hello, Ada' })).toBeVisible();
}

async function signIn(page: Page, email: string, password: string): Promise<void> {
    await page.goto('/login');
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password', { exact: true }).fill(password);
    await page.getByRole('button', { name: 'Log in' }).click();
    await expectDashboard(page);
}

async function signOut(page: Page): Promise<void> {
    await page.getByRole('button', { name: 'Account menu' }).click();
    await page.getByRole('button', { name: 'Log out' }).click();
    await expect(page).toHaveURL('/');

    // The session is gone, not only the page.
    await page.goto('/dashboard');
    await expect(page).toHaveURL('/login');
}

test('a new user can sign up, verify, sign in and reset the password', async ({ page, request }) => {
    // A new address for each run, so that a run never meets the account of an earlier one.
    const email = `e2e-${randomUUID()}@example.com`;

    await test.step('sign up', async () => {
        await page.goto('/register');
        await page.getByLabel('First name').fill('Ada');
        await page.getByLabel('Last name').fill('Lovelace');
        await page.getByLabel('Email').fill(email);
        await page.getByLabel('Password', { exact: true }).fill(PASSWORD);
        await page.getByLabel('Confirm password').fill(PASSWORD);
        await page.getByRole('button', { name: 'Create account' }).click();
        await expect(page.getByRole('heading', { name: 'Check your inbox' })).toBeVisible();
    });

    await test.step('verify the email address', async () => {
        const message = await emailTo(request, email, 'Verify your email address');
        await follow(page, message, 'Verify email address');
        await expectDashboard(page);
    });

    await test.step('sign out', () => signOut(page));

    await test.step('sign in', async () => {
        await signIn(page, email, PASSWORD);
        await signOut(page);
    });

    await test.step('reset the password', async () => {
        await page.getByRole('link', { name: 'Forgot password?' }).click();
        // The sign-in page has an email field too, so wait until this page is here.
        await expect(page.getByRole('heading', { name: 'Forgot your password?' })).toBeVisible();
        await page.getByLabel('Email').fill(email);
        await page.getByRole('button', { name: 'Send reset link' }).click();
        await expect(
            page.getByText("If that email has an account, we've sent it a password reset link."),
        ).toBeVisible();

        const message = await emailTo(request, email, 'Reset your password');
        await follow(page, message, 'Reset password');
        await page.getByLabel('New password').fill(NEW_PASSWORD);
        await page.getByLabel('Confirm password').fill(NEW_PASSWORD);
        await page.getByRole('button', { name: 'Reset password' }).click();
        await expect(page.getByText('Your password has been reset.')).toBeVisible();
    });

    await test.step('sign in with the new password', () => signIn(page, email, NEW_PASSWORD));
});
