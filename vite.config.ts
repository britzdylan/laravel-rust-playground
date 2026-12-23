import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';

export default defineConfig(({ isSsrBuild }) => ({
    lint: {
        ignorePatterns: [
            'public/**',
            'bootstrap/ssr/**',
            'storage/**',
            'target/**',
            'patches/**',
            'test-results/**',
            '.claude/skills/**',
        ],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
        plugins: ['eslint', 'typescript', 'unicorn', 'oxc', 'react'],
        // Text for users goes through `t`. Product names are the same in each language.
        rules: { 'react/jsx-no-literals': ['error', { allowedStrings: ['Laravel Rust', 'Laravel Rust v'] }] },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: ['**/*.md', 'patches/**', 'resources/views/**', '.claude/skills/**'],
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: 'resources/js/app.tsx',
            refresh: ['resources/views/**'],
            detectTls: false,
        }),
        inertia(),
        react(),
        tailwindcss(),
    ]),
    ssr: isSsrBuild ? { noExternal: true } : undefined,
    server: {
        host: 'localhost',
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
}));
