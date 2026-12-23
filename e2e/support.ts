import { randomUUID } from 'node:crypto';

import { expect, type APIRequestContext, type Locator, type Page } from '@playwright/test';

import { emailTo } from './mailbox';

export const PASSWORD = 'Secret123';
export const NARROW = { width: 375, height: 812 };
export const WIDE = { width: 1280, height: 800 };

/** A new address for each run, so that a run never meets the account of an earlier one. */
export function newAddress(): string {
    return `e2e-${randomUUID()}@example.com`;
}

/** Open the link behind the button of an email. */
export async function follow(page: Page, email: string, button: string): Promise<void> {
    await page.setContent(email);
    const href = await page.getByRole('link', { name: button }).getAttribute('href');
    await page.goto(href!);
}

/** Sign up Ada Lovelace. It ends on the page that asks for the verification. */
export async function signUp(page: Page, email: string): Promise<void> {
    await page.goto('/register');
    await page.getByLabel('First name').fill('Ada');
    await page.getByLabel('Last name').fill('Lovelace');
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password', { exact: true }).fill(PASSWORD);
    await page.getByLabel('Confirm password').fill(PASSWORD);
    await page.getByRole('button', { name: 'Create account' }).click();
    await expect(page.getByRole('heading', { name: 'Check your inbox' })).toBeVisible();
}

export async function verify(page: Page, request: APIRequestContext, email: string): Promise<void> {
    const message = await emailTo(request, email, 'Verify your email address');
    await follow(page, message, 'Verify email address');
    await expectDashboard(page);
}

/** A new verified account. It ends on the dashboard, signed in, with the message about it. */
export async function createAccount(page: Page, request: APIRequestContext): Promise<string> {
    const email = newAddress();
    await signUp(page, email);
    await verify(page, request, email);

    return email;
}

export async function expectDashboard(page: Page): Promise<void> {
    await expect(page).toHaveURL('/dashboard');
    await expect(page.getByRole('heading', { name: 'Hello, :name'.replace(':name', 'Ada') })).toBeVisible();
}

export function accountMenu(page: Page): Locator {
    return page.getByRole('button', { name: 'Account menu' });
}

export function mainNavigation(within: Page | Locator): Locator {
    return within.getByRole('navigation', { name: 'Main', exact: true });
}

export async function signOut(page: Page): Promise<void> {
    await accountMenu(page).click();
    await page.getByRole('menuitem', { name: 'Log out' }).click();
    await expect(page).toHaveURL('/');

    // The session is gone, not only the page.
    await page.goto('/dashboard');
    await expect(page).toHaveURL('/login');
}

/**
 * The page that is open, on a narrow and a wide screen, with a light and a dark device. It does not
 * load the page again, because the rate limits count each load of some pages.
 */
export async function expectFitsEachScreen(page: Page): Promise<void> {
    const html = page.locator('html');
    const background = () => page.evaluate(() => getComputedStyle(document.body).backgroundColor);
    const overflow = () =>
        page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    const original = page.viewportSize()!;

    await page.emulateMedia({ colorScheme: 'light' });
    await expect(html).not.toContainClass('dark');
    const light = await background();

    for (const size of [NARROW, WIDE]) {
        await page.setViewportSize(size);
        // The sidebar changes its parts in a script and then moves. Measure when that is done.
        await page.waitForTimeout(300);

        for (const colorScheme of ['light', 'dark'] as const) {
            const where = `${page.url()} at ${size.width}px, ${colorScheme}`;
            await page.emulateMedia({ colorScheme });

            if (colorScheme === 'dark') {
                await expect(html, where).toContainClass('dark');
                await expect.poll(background, { message: `${where}: background` }).not.toBe(light);
            } else {
                await expect(html, where).not.toContainClass('dark');
                await expect.poll(background, { message: `${where}: background` }).toBe(light);
            }

            await expect.poll(overflow, { message: `${where}: sideways scroll` }).toBeLessThanOrEqual(0);
            expect(await page.evaluate(() => getComputedStyle(document.body).fontFamily), where).toContain('Geist');
        }
    }

    await page.emulateMedia({ colorScheme: 'light' });
    await page.setViewportSize(original);
}
