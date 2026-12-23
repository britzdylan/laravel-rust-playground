import { expect, test, type Locator, type Page } from '@playwright/test';

import {
    NARROW,
    WIDE,
    accountMenu,
    createAccount,
    expectDashboard,
    expectFitsEachScreen,
    mainNavigation,
    signOut,
    text,
} from './support';

const dashboardLink = (within: Locator) => within.getByRole('link', { name: text('dashboard.title'), exact: true });
const settingsLink = (within: Locator) => within.getByRole('link', { name: text('layout.settings'), exact: true });

/** Press `Tab` until the target has the focus. A target that the keyboard cannot reach fails. */
async function tabTo(page: Page, target: Locator): Promise<void> {
    for (let presses = 0; presses < 20; presses += 1) {
        await page.keyboard.press('Tab');

        if (await target.evaluate((element) => element === document.activeElement)) {
            return;
        }
    }

    await expect(target).toBeFocused();
}

test('US2.10 a visitor who is not signed in gets the sign-in page', async ({ page }) => {
    for (const path of ['/dashboard', '/settings/appearance']) {
        await page.goto(path);
        await expect(page).toHaveURL('/login');
    }
});

test('US2 a user moves around with the sidebar and the account menu', async ({ page, request, context }) => {
    test.slow();
    const email = await createAccount(page, request);
    const navigation = mainNavigation(page);
    const toggle = page.getByRole('button', { name: text('ui.sidebar.toggle') });
    const sidebar = page.getByRole('dialog', { name: text('ui.sidebar.title') });
    const closeMenu = page.getByRole('button', { name: text('layout.close_menu') });
    let applicationName = '';

    await test.step('US2.1 the sidebar on a wide screen', async () => {
        await page.setViewportSize(WIDE);
        await page.goto('/dashboard');
        await expect(page).toHaveTitle(/ · /);
        applicationName = (await page.title()).split(' · ')[1];

        await expect(navigation).toBeVisible();
        await expect(dashboardLink(navigation)).toHaveAttribute('aria-current', 'page');
        await expect(settingsLink(navigation)).not.toHaveAttribute('aria-current', 'page');
        await expect(toggle).toHaveCount(0);
        await expect(closeMenu).toHaveCount(0);
        await expect(page.getByRole('main')).toHaveCount(1);

        // The name is in the column of the sidebar, left of the content.
        const name = page.getByText(applicationName, { exact: true }).filter({ visible: true }).first();
        await expect(name).toBeVisible();
        const nameBox = (await name.boundingBox())!;
        expect(nameBox.x + nameBox.width).toBeLessThanOrEqual((await page.getByRole('main').boundingBox())!.x);

        await settingsLink(navigation).click();
        await expect(page).toHaveURL('/settings/appearance');
        await expect(settingsLink(navigation)).toHaveAttribute('aria-current', 'page');
        await expect(dashboardLink(navigation)).not.toHaveAttribute('aria-current', 'page');

        const settings = page.getByRole('navigation', { name: text('settings.navigation'), exact: true });
        await expect(settings.getByRole('link', { name: text('settings.appearance.title') })).toHaveAttribute(
            'aria-current',
            'page',
        );
    });

    await test.step('the sidebar changes at 768 px, and the name of the account menu at 640 px', async () => {
        await page.goto('/dashboard');

        await page.setViewportSize({ width: 768, height: 800 });
        await expect(navigation).toBeVisible();
        await expect(toggle).toHaveCount(0);

        await page.setViewportSize({ width: 767, height: 800 });
        await expect(toggle).toBeVisible();
        await expect(navigation).toBeHidden();

        await page.setViewportSize({ width: 640, height: 800 });
        await expect(accountMenu(page)).toHaveAccessibleName(`${text('layout.account_menu')} Ada`);

        await page.setViewportSize({ width: 639, height: 800 });
        await expect(accountMenu(page)).toHaveAccessibleName(text('layout.account_menu'));
    });

    await test.step('US2.9 Control+b does nothing', async () => {
        await page.setViewportSize(WIDE);
        await page.goto('/dashboard');
        await expect(navigation).toBeInViewport();
        const before = await navigation.boundingBox();

        for (const shortcut of ['Control+b', 'Meta+b']) {
            await page.keyboard.press(shortcut);
            // A sidebar that moves away is done by now.
            await page.waitForTimeout(500);

            await expect(navigation).toBeInViewport();
            expect(await navigation.boundingBox(), shortcut).toEqual(before);
        }

        await expect(page).toHaveURL('/dashboard');
    });

    await test.step('US2.5 the skip link is the first stop of the keyboard', async () => {
        await page.goto('/dashboard');
        await page.keyboard.press('Tab');
        await expect(page.getByRole('link', { name: text('layout.skip_to_content') })).toBeFocused();
        await page.keyboard.press('Enter');
        await expect(page.locator('#content')).toBeFocused();
    });

    await test.step('US2.5 the keyboard opens the account menu and moves in it', async () => {
        await page.goto('/dashboard');
        await expect(accountMenu(page)).toHaveAccessibleName(`${text('layout.account_menu')} Ada`);
        await tabTo(page, accountMenu(page));
        await page.keyboard.press('Enter');
        await expect(page.getByRole('menuitem', { name: text('layout.settings') })).toBeFocused();
        await page.keyboard.press('ArrowDown');
        await expect(page.getByRole('menuitem', { name: text('auth.logout') })).toBeFocused();
    });

    await test.step('US2.2 the sidebar on a narrow screen', async () => {
        await page.setViewportSize(NARROW);
        await page.goto('/dashboard');
        await expect(toggle).toBeVisible();
        await expect(navigation).toBeHidden();

        await toggle.click();
        await expect(sidebar).toBeVisible();
        await expect(sidebar.getByText(applicationName, { exact: true })).toBeVisible();
        await expect(dashboardLink(mainNavigation(sidebar))).toHaveAttribute('aria-current', 'page');
        await expect(sidebar.getByRole('button', { name: text('layout.close_menu') })).toBeVisible();

        await settingsLink(mainNavigation(sidebar)).click();
        await expect(page).toHaveURL('/settings/appearance');
        await expect(sidebar).toBeHidden();

        await toggle.click();
        await sidebar.getByRole('button', { name: text('layout.close_menu') }).click();
        await expect(sidebar).toBeHidden();
        await expect(page).toHaveURL('/settings/appearance');
    });

    await test.step('US2.7 Escape closes the sidebar', async () => {
        await toggle.click();
        await expect(sidebar).toBeVisible();
        await page.keyboard.press('Escape');

        await expect(sidebar).toBeHidden();
        await expect(toggle).toBeFocused();
        await expect(page).toHaveURL('/settings/appearance');
    });

    await test.step('US2.7 a click outside closes the sidebar', async () => {
        await toggle.click();
        await expect(sidebar).toBeVisible();
        await page.mouse.click(NARROW.width - 10, NARROW.height / 2);

        await expect(sidebar).toBeHidden();
        await expect(page).toHaveURL('/settings/appearance');
    });

    const screens = [
        { size: NARROW, name: text('layout.account_menu') },
        { size: WIDE, name: `${text('layout.account_menu')} Ada` },
    ];

    for (const { size, name } of screens) {
        await test.step(`US2.3 and US2.8 the account menu at ${size.width} px`, async () => {
            await page.setViewportSize(size);
            await page.goto('/dashboard');
            await expect(accountMenu(page)).toHaveAccessibleName(name);
            await accountMenu(page).click();

            const menu = page.getByRole('menu');
            const items = menu.getByRole('menuitem');
            await expect(menu).toContainText('Ada Lovelace');
            await expect(menu).toContainText(email);
            await expect(items).toHaveCount(2);
            await expect(items.nth(0)).toHaveAccessibleName(text('layout.settings'));
            await expect(items.nth(1)).toHaveAccessibleName(text('auth.logout'));

            await page.keyboard.press('Escape');
            await expect(menu).toBeHidden();
            await expect(accountMenu(page)).toBeFocused();
            await page.reload();
            await expectDashboard(page);

            await accountMenu(page).click();
            await items.nth(0).click();
            await expect(page).toHaveURL('/settings/appearance');
        });
    }

    for (const path of ['/dashboard', '/settings/appearance']) {
        await test.step(`US2.6 ${path} fits each screen`, async () => {
            await page.setViewportSize(WIDE);
            await page.goto(path);
            await expect(navigation).toBeVisible();

            await expectFitsEachScreen(page);
        });
    }

    await test.step('US2.11 the layout changes at 48rem of the default font size', async () => {
        // A tab of its own, so that the font size does not stay for the next step.
        const tab = await context.newPage();
        const browser = await context.newCDPSession(tab);
        const inTab = mainNavigation(tab);
        const tabToggle = tab.getByRole('button', { name: text('ui.sidebar.toggle') });
        const tabSidebar = tab.getByRole('dialog', { name: text('ui.sidebar.title') });

        const openDashboard = async (fontSize: number, width: number, wide: boolean) => {
            await browser.send('Page.setFontSizes', { fontSizes: { standard: fontSize } });
            await tab.setViewportSize({ width, height: 800 });
            await tab.goto('/dashboard');
            await expectDashboard(tab);
            // The browser took the font size.
            expect(await tab.evaluate(() => matchMedia('(min-width: 48rem)').matches)).toBe(wide);
        };

        // (a) 48rem is 960 px.
        await openDashboard(20, 800, false);
        await expect(tabToggle).toBeVisible();
        await expect(inTab).toBeHidden();
        // No column takes room beside the content.
        expect((await tab.getByRole('main').boundingBox())!.x).toBeLessThan(50);

        await tabToggle.click();
        await expect(mainNavigation(tabSidebar)).toBeInViewport();
        await expect(tabSidebar.getByRole('button', { name: text('layout.close_menu') })).toBeVisible();

        // (b) 48rem is 576 px.
        await openDashboard(12, 700, true);
        await expect(inTab).toBeInViewport();
        await expect(tabToggle).toHaveCount(0);
        await expect(tabSidebar).toHaveCount(0);
        // Nothing lies over the links.
        await settingsLink(inTab).click({ trial: true });

        await tab.close();
    });

    await test.step('US2.4 sign out', async () => {
        await page.goto('/dashboard');
        await signOut(page);
    });
});
