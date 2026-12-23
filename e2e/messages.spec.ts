import { expect, test, type Page } from '@playwright/test';

import { createAccount, expectDashboard, mainNavigation, newAddress, text } from './support';

const VERIFIED = text('auth.verify_email.verified');

const notifications = (page: Page) => page.getByRole('region', { name: text('ui.notifications') });
const themeGroup = (page: Page) => page.getByRole('group', { name: text('settings.appearance.theme') });

async function openSettings(page: Page): Promise<void> {
    await mainNavigation(page)
        .getByRole('link', { name: text('layout.settings'), exact: true })
        .click();
    await expect(page).toHaveURL('/settings/appearance');
    await expect(themeGroup(page)).toBeVisible();
}

async function expectNoMessage(page: Page): Promise<void> {
    // A message that comes back is on the page by now, and stays longer than this check.
    await page.waitForTimeout(500);
    await expect(page.getByText(VERIFIED)).toHaveCount(0, { timeout: 1_000 });
}

test('US3.5 a message on a page without the sidebar shows one time', async ({ page }) => {
    const sent = text('auth.forgot_password.link_sent');

    await page.goto('/forgot-password');
    await page.getByLabel(text('auth.fields.email')).fill(newAddress());
    await page.getByRole('button', { name: text('auth.forgot_password.submit') }).click();

    await expect(page.getByRole('status').filter({ hasText: sent })).toHaveCount(1);
    // A second copy, from a toast, is on the page by now.
    await page.waitForTimeout(500);
    await expect(page.getByText(sent)).toHaveCount(1);
    await expect(notifications(page).getByText(sent)).toHaveCount(0);
});

test('US3 a signed-in user sees the result of an action as a message', async ({ page, request }) => {
    test.slow();

    await test.step('US3.1 the message stays on the next page', async () => {
        await createAccount(page, request);
        await expect(notifications(page)).toContainText(VERIFIED);

        await openSettings(page);
        await expect(notifications(page)).toContainText(VERIFIED);
    });

    await test.step('US3.2 "Dismiss" removes the message', async () => {
        await notifications(page)
            .getByRole('button', { name: text('ui.dismiss') })
            .click();
        await expect(page.getByText(VERIFIED)).toHaveCount(0);
    });

    await test.step('US3.4 a dismissed message does not come back', async () => {
        await mainNavigation(page)
            .getByRole('link', { name: text('dashboard.title'), exact: true })
            .click();
        await expectDashboard(page);
        await expectNoMessage(page);

        await page.goBack();
        await expect(themeGroup(page)).toBeVisible();
        await expectNoMessage(page);

        // The page that got the message.
        await page.goBack();
        await expectDashboard(page);
        await expectNoMessage(page);
    });

    await test.step('US3.3 the message goes away after 6 seconds', async () => {
        // A second new account needs a visitor who is not signed in.
        await page.context().clearCookies();
        await createAccount(page, request);
        await expect(notifications(page)).toContainText(VERIFIED);
        // The pointer on a message holds it.
        await page.mouse.move(0, 0);

        await page.waitForTimeout(4_000);
        await expect(notifications(page)).toContainText(VERIFIED);
        await expect(page.getByText(VERIFIED)).toHaveCount(0, { timeout: 6_000 });
    });

    await test.step('US3.4 a message that timed out does not come back', async () => {
        await openSettings(page);
        await expectNoMessage(page);

        await page.goBack();
        await expectDashboard(page);
        await expectNoMessage(page);
    });
});
