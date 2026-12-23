import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

import { toast, ToastProvider } from './components/ui/toast';
import { watchTheme } from './theme';
import { watchStatus } from './toast';

if (typeof document !== 'undefined') {
    watchStatus();
    watchTheme();
}

void createInertiaApp({
    serverHead: true,
    progress: {
        color: 'var(--primary)',
    },
    // Each page renders its own layout, so the list of messages lives above the pages.
    withApp: (app) => <ToastProvider toastManager={toast}>{app}</ToastProvider>,
});

if (typeof document !== 'undefined') {
    // The server sets `lang` and `dir` on the first load only.
    router.on('navigate', (event) => {
        const { locale, dir } = event.detail.page.props;

        if (typeof locale === 'string') {
            document.documentElement.lang = locale;
            document.documentElement.dir = String(dir);
        }
    });
}

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
