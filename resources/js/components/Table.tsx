import type { ReactNode } from 'react';

export interface Column<Row> {
    key: string;
    header: string;
    cell: (row: Row) => ReactNode;
}

interface Props<Row> {
    caption: string;
    columns: Column<Row>[];
    rows: Row[];
    rowKey: (row: Row) => string | number;
}

export default function Table<Row>({ caption, columns, rows, rowKey }: Props<Row>) {
    return (
        // A wide table scrolls, and the keyboard must be able to scroll it.
        <div
            role="region"
            aria-label={caption}
            tabIndex={0}
            className="overflow-x-auto rounded-lg border border-line bg-surface"
        >
            <table className="w-full text-left text-sm">
                <caption className="sr-only">{caption}</caption>
                <thead className="border-b border-line text-muted">
                    <tr>
                        {columns.map((column) => (
                            <th key={column.key} scope="col" className="px-4 py-2 font-medium whitespace-nowrap">
                                {column.header}
                            </th>
                        ))}
                    </tr>
                </thead>
                <tbody className="divide-y divide-line">
                    {rows.map((row) => (
                        <tr key={rowKey(row)}>
                            {columns.map((column) => (
                                <td key={column.key} className="px-4 py-3">
                                    {column.cell(row)}
                                </td>
                            ))}
                        </tr>
                    ))}
                </tbody>
            </table>
        </div>
    );
}
