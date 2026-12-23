import type { ReactNode } from 'react';

import { TableBody, TableCaption, TableCell, TableHead, TableHeader, TableRow, Table as TableRoot } from './ui/table';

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
        // A wide table scrolls, and the keyboard must be able to scroll it. So this region scrolls,
        // and not the container inside the part.
        <div
            role="region"
            aria-label={caption}
            tabIndex={0}
            className="overflow-x-auto rounded-lg border bg-card outline-none focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 *:data-[slot=table-container]:overflow-visible"
        >
            <TableRoot>
                <TableCaption className="sr-only mt-0">{caption}</TableCaption>
                <TableHeader>
                    <TableRow>
                        {columns.map((column) => (
                            <TableHead key={column.key} scope="col">
                                {column.header}
                            </TableHead>
                        ))}
                    </TableRow>
                </TableHeader>
                <TableBody>
                    {rows.map((row) => (
                        <TableRow key={rowKey(row)}>
                            {columns.map((column) => (
                                <TableCell key={column.key}>{column.cell(row)}</TableCell>
                            ))}
                        </TableRow>
                    ))}
                </TableBody>
            </TableRoot>
        </div>
    );
}
