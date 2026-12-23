import type { ReactNode } from 'react';

interface Props {
    title: string;
    description?: string;
    /** The action that adds the first item. */
    children?: ReactNode;
}

export default function EmptyState({ title, description, children }: Props) {
    return (
        <div className="flex flex-col items-center gap-2 rounded-lg border border-dashed border-line px-6 py-10 text-center">
            <p className="font-medium">{title}</p>
            {description && <p className="text-sm text-muted">{description}</p>}
            {children}
        </div>
    );
}
