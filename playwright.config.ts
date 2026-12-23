import { defineConfig, devices } from '@playwright/test';

// Not the port of `npm run dev`, so the test never uses a server that it did not start.
const port = '8100';
const url = `http://127.0.0.1:${port}`;

export default defineConfig({
    testDir: 'e2e',
    forbidOnly: Boolean(process.env.CI),
    use: { ...devices['Desktop Chrome'], baseURL: url, locale: 'en-US', screenshot: 'only-on-failure' },
    webServer: {
        // The app, and the queue worker that sends its emails.
        command:
            'cargo run --quiet -- migrate --force && concurrently --kill-others "cargo run --quiet" "cargo run --quiet -- queue:work"',
        url: `${url}/ready`,
        reuseExistingServer: false,
        stdout: 'pipe',
        // These win over `.env`: the test needs a real queue and Mailpit.
        env: {
            APP_URL: url,
            APP_LOCALE: 'en',
            SERVER_PORT: port,
            // The rate limits count in the cache. In memory, a run does not meet the count of the last one.
            CACHE_STORE: 'memory',
            QUEUE_CONNECTION: 'database',
            MAIL_MAILER: 'smtp',
            MAIL_HOST: '127.0.0.1',
            MAIL_PORT: process.env.MAILPIT_SMTP_PORT ?? '1025',
        },
    },
});
