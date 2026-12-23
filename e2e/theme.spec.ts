import { expect, test, type Page } from '@playwright/test';

import { accountMenu, createAccount, text } from './support';

const themeGroup = (page: Page) => page.getByRole('group', { name: text('settings.appearance.theme') });

function radio(page: Page, choice: 'light' | 'dark' | 'system') {
    return themeGroup(page).getByRole('radio', { name: text(`settings.appearance.${choice}`), exact: true });
}

test('US4 a user chooses the theme, and the choice stays', async ({ page, request, context }) => {
    test.slow();
    const html = page.locator('html');
    await createAccount(page, request);

    await test.step('US4.1 "System" is the choice of a new browser', async () => {
        await page.goto('/settings/appearance');

        const radios = themeGroup(page).getByRole('radio');
        await expect(radios).toHaveCount(3);
        await expect(radios.nth(0)).toHaveAccessibleName(text('settings.appearance.light'));
        await expect(radios.nth(1)).toHaveAccessibleName(text('settings.appearance.dark'));
        await expect(radios.nth(2)).toHaveAccessibleName(text('settings.appearance.system'));
        await expect(radio(page, 'system')).toBeChecked();
    });

    await test.step('US4.3 "Light" wins over a dark device', async () => {
        await page.emulateMedia({ colorScheme: 'dark' });
        await expect(html).toContainClass('dark');

        await radio(page, 'light').click();
        await expect(radio(page, 'light')).toBeChecked();
        await expect(html).not.toContainClass('dark');

        await page.reload();
        await expect(radio(page, 'light')).toBeChecked();
        await expect(html).not.toContainClass('dark');
    });

    await test.step('US4.4 "System" follows the device without a reload', async () => {
        await page.emulateMedia({ colorScheme: 'light' });
        await radio(page, 'system').click();
        await expect(radio(page, 'system')).toBeChecked();
        await expect(html).not.toContainClass('dark');

        await page.emulateMedia({ colorScheme: 'dark' });
        await expect(html).toContainClass('dark');

        await page.emulateMedia({ colorScheme: 'light' });
        await expect(html).not.toContainClass('dark');
    });

    await test.step('US4.5 the arrow keys choose', async () => {
        await radio(page, 'light').click();
        await radio(page, 'light').focus();
        await page.keyboard.press('ArrowRight');

        await expect(radio(page, 'dark')).toBeChecked();
        await expect(radio(page, 'dark')).toBeFocused();
        await expect(html).toContainClass('dark');
    });

    await test.step('US4.6 an unknown stored value counts as "System"', async () => {
        await page.evaluate(() => localStorage.setItem('theme', 'purple'));
        await page.emulateMedia({ colorScheme: 'dark' });
        await page.reload();

        await expect(radio(page, 'system')).toBeChecked();
        await expect(html).toContainClass('dark');

        await page.emulateMedia({ colorScheme: 'light' });
        await expect(html).not.toContainClass('dark');
    });

    await test.step('US4.7 a blocked storage keeps the choice until a reload', async () => {
        const blocked = await context.newPage();
        const errors: Error[] = [];
        blocked.on('pageerror', (error) => errors.push(error));
        await blocked.addInitScript(() => {
            const refuse = () => {
                throw new DOMException('The storage is blocked.', 'SecurityError');
            };
            Object.defineProperty(window, 'localStorage', {
                configurable: true,
                get: () => ({ getItem: refuse, setItem: refuse, removeItem: refuse }),
            });
        });
        await blocked.emulateMedia({ colorScheme: 'light' });
        await blocked.goto('/settings/appearance');

        await radio(blocked, 'dark').click();
        await expect(blocked.locator('html')).toContainClass('dark');
        await expect(themeGroup(blocked)).toBeVisible();

        await blocked.reload();
        await expect(themeGroup(blocked)).toBeVisible();
        await expect(blocked.locator('html')).not.toContainClass('dark');
        expect(errors).toEqual([]);
        await blocked.close();
    });

    await test.step('US4.2 "Dark" wins over a light device, also after sign-out', async () => {
        await page.emulateMedia({ colorScheme: 'light' });
        await page.goto('/settings/appearance');
        await expect(html).not.toContainClass('dark');

        await radio(page, 'dark').click();
        await expect(html).toContainClass('dark');

        await page.reload();
        await expect(radio(page, 'dark')).toBeChecked();
        await expect(html).toContainClass('dark');

        await accountMenu(page).click();
        await page.getByRole('menuitem', { name: text('auth.logout') }).click();
        await expect(page).toHaveURL('/');
        await expect(page.getByRole('heading', { name: text('welcome.heading') })).toBeVisible();
        await expect(html).toContainClass('dark');

        await page.reload();
        await expect(html).toContainClass('dark');
    });
});
