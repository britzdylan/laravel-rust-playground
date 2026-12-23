import * as React from 'react';

// The exact opposite of Tailwind's `md:`. A width in `px` differs from it when the default font size
// of the browser is not 16px.
const QUERY = '(width < 48rem)';

function subscribe(onChange: () => void): () => void {
    const mql = window.matchMedia(QUERY);
    mql.addEventListener('change', onChange);

    return () => mql.removeEventListener('change', onChange);
}

export function useIsMobile() {
    return React.useSyncExternalStore(
        subscribe,
        () => window.matchMedia(QUERY).matches,
        () => false,
    );
}
