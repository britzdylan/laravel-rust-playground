import { useSyncExternalStore } from 'react';

export type Theme = 'light' | 'dark' | 'system';

// `resources/views/app.html` reads the same key before the first paint.
const KEY = 'theme';

const listeners = new Set<() => void>();

function storedTheme(): Theme {
    try {
        const theme = localStorage.getItem(KEY);

        return theme === 'light' || theme === 'dark' ? theme : 'system';
    } catch {
        return 'system';
    }
}

function systemIsDark(): MediaQueryList {
    return window.matchMedia('(prefers-color-scheme: dark)');
}

function apply(theme: Theme = storedTheme()): void {
    const dark = theme === 'dark' || (theme === 'system' && systemIsDark().matches);

    document.documentElement.classList.toggle('dark', dark);
}

function notify(): void {
    apply();
    listeners.forEach((listener) => listener());
}

export function setTheme(theme: Theme): void {
    try {
        localStorage.setItem(KEY, theme);
    } catch {
        // Storage is blocked. The choice lasts until the next full page load.
    }

    apply(theme);
    listeners.forEach((listener) => listener());
}

/** Follows changes of the device setting, and of the choice in another tab. */
export function watchTheme(): void {
    systemIsDark().addEventListener('change', notify);
    window.addEventListener('storage', notify);
}

function subscribe(listener: () => void): () => void {
    listeners.add(listener);

    return () => listeners.delete(listener);
}

export function useTheme(): Theme {
    return useSyncExternalStore(subscribe, storedTheme, () => 'system');
}
