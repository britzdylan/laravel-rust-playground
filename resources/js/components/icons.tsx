function Icon({ path }: { path: string }) {
    return (
        <svg aria-hidden viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" className="size-5">
            <path strokeLinecap="round" d={path} />
        </svg>
    );
}

export function MenuIcon() {
    return <Icon path="M4 7h16M4 12h16M4 17h16" />;
}

export function CloseIcon() {
    return <Icon path="M6 6l12 12M18 6L6 18" />;
}
