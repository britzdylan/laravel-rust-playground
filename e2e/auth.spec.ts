import { randomUUID } from 'node:crypto';

import { expect, test, type Page } from '@playwright/test';

import en from '../resources/lang/en.json' with { type: 'json' };
import { emailTo } from './mailbox';

const PASSWORD = 'Secret123';
const NEW_PASSWORD = 'Changed456';

/** The text of the language file, so that a new text does not break the test. */
function text(key: keyof typeof en): string {
    return en[key] as string;
}

/** Open the link behind the button of an email. */
async function follow(page: Page, email: string, button: string): Promise<void> {
    await page.setContent(email);
    const href = await page.getByRole('link', { name: button }).getAttribute('href');
    await page.goto(href!);
}

async function expectDashboard(page: Page): Promise<void> {
    await expect(page).toHaveURL('/dashboard');
    await expect(page.getByRole('heading', { name: text('dashboard.greeting').replace(':name', 'Ada') })).toBeVisible();
}

async function signIn(page: Page, email: string, password: string): Promise<void> {
    await page.goto('/login');
    await page.getByLabel(text('auth.fields.email')).fill(email);
    await page.getByLabel(text('auth.fields.password'), { exact: true }).fill(password);
    await page.getByRole('button', { name: text('auth.login.submit') }).click();
    await expectDashboard(page);
}

async function signOut(page: Page): Promise<void> {
    await page.getByRole('button', { name: text('layout.account_menu') }).click();
    await page.getByRole('button', { name: text('auth.logout') }).click();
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
        await page.getByLabel(text('auth.fields.first_name')).fill('Ada');
        await page.getByLabel(text('auth.fields.last_name')).fill('Lovelace');
        await page.getByLabel(text('auth.fields.email')).fill(email);
        await page.getByLabel(text('auth.fields.password'), { exact: true }).fill(PASSWORD);
        await page.getByLabel(text('auth.fields.password_confirmation')).fill(PASSWORD);
        await page.getByRole('button', { name: text('auth.register.submit') }).click();
        await expect(page.getByRole('heading', { name: text('auth.verify_email.title') })).toBeVisible();
    });

    await test.step('verify the email address', async () => {
        const message = await emailTo(request, email, text('mail.verify.subject'));
        await follow(page, message, text('mail.verify.action'));
        await expectDashboard(page);
    });

    await test.step('sign out', () => signOut(page));

    await test.step('sign in', async () => {
        await signIn(page, email, PASSWORD);
        await signOut(page);
    });

    await test.step('reset the password', async () => {
        await page.getByRole('link', { name: text('auth.login.forgot_password') }).click();
        // The sign-in page has an email field too, so wait until this page is here.
        await expect(page.getByRole('heading', { name: text('auth.forgot_password.title') })).toBeVisible();
        await page.getByLabel(text('auth.fields.email')).fill(email);
        await page.getByRole('button', { name: text('auth.forgot_password.submit') }).click();
        await expect(page.getByText(text('auth.forgot_password.link_sent'))).toBeVisible();

        const message = await emailTo(request, email, text('mail.reset.subject'));
        await follow(page, message, text('mail.reset.action'));
        await page.getByLabel(text('auth.fields.new_password')).fill(NEW_PASSWORD);
        await page.getByLabel(text('auth.fields.password_confirmation')).fill(NEW_PASSWORD);
        await page.getByRole('button', { name: text('auth.reset_password.submit') }).click();
        await expect(page.getByText(text('auth.reset_password.done'))).toBeVisible();
    });

    await test.step('sign in with the new password', () => signIn(page, email, NEW_PASSWORD));
});
