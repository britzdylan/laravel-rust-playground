import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#F53003',
    },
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
