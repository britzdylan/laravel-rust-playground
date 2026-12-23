import { expect, test } from '@playwright/test';

import { expectFitsEachScreen, text } from './support';

test('US1.4 the welcome page has its three links, and fits each screen (US1.3)', async ({ page }) => {
    await page.goto('/');
    await expect(page.getByRole('heading', { name: text('welcome.heading') })).toBeVisible();
    await expect(page.getByText(/Laravel Rust v\s*\d+\.\d+/)).toBeVisible();

    const links = [
        [text('welcome.documentation'), 'https://laravel.com/rust/docs'],
        ['Laravel Rust', 'https://laravel.com/rust'],
        [text('welcome.deploy'), 'https://cloud.laravel.com'],
    ];

    for (const [name, address] of links) {
        const link = page.getByRole('link', { name, exact: true });
        await expect(link).toHaveAttribute('href', address);
        await expect(link).toHaveAttribute('target', '_blank');
    }

    await expectFitsEachScreen(page);
});

const signInPages = [
    ['/login', text('auth.login.title')],
    ['/register', text('auth.register.title')],
    ['/forgot-password', text('auth.forgot_password.title')],
];

for (const [path, title] of signInPages) {
    test(`US1.3 ${path} fits each screen`, async ({ page }) => {
        await page.goto(path);
        await expect(page.getByRole('heading', { name: title })).toBeVisible();

        await expectFitsEachScreen(page);
    });
}

test('US1.7 an expired reset link offers a new one, and fits each screen (US1.3)', async ({ page }) => {
    await page.goto('/reset-password/not-a-token');
    await expect(page.getByRole('heading', { name: text('auth.reset_password.expired_title') })).toBeVisible();
    await expect(page.getByRole('link', { name: text('auth.reset_password.request_new') })).toHaveAttribute(
        'href',
        /\/forgot-password$/,
    );
    await expect(page.locator('input[type="password"]')).toHaveCount(0);

    await expectFitsEachScreen(page);
});

test('US1.8 a page that does not exist says so, and fits each screen (US1.3)', async ({ page }) => {
    const response = await page.goto('/no-such-page');

    expect(response!.status()).toBe(404);
    await expect(page.getByText('404', { exact: true })).toBeVisible();
    await expect(page.getByText(text('error.not_found'), { exact: true })).toBeVisible();

    await expectFitsEachScreen(page);
});
