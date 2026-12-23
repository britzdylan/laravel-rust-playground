import { usePage } from '@inertiajs/react';
import { ArrowUpRightIcon } from 'lucide-react';
import type { ReactNode } from 'react';

import { buttonVariants } from '../components/ui/button';
import { Card, CardContent } from '../components/ui/card';
import { useTranslation } from '../lang';
import { cn } from '../lib/utils';
import type { SharedProps } from '../types';
import { RustArtwork } from '../welcome/artwork';

// Where a sentence takes its link, so that each language can put the link where it belongs.
const LINK = '\u0000';

const TEXT_LINK = cn(buttonVariants({ variant: 'link' }), 'h-auto gap-1 p-0 underline');

interface Props {
    laravelVersion: string;
}

export default function Welcome({ laravelVersion }: Props) {
    const { t } = useTranslation();
    const { name } = usePage<SharedProps>().props;

    return (
        <div className="flex min-h-screen flex-col items-center bg-background p-6 text-foreground lg:justify-center lg:p-8">
            <div className="flex w-full items-center justify-center opacity-100 transition-opacity duration-750 lg:grow starting:opacity-0">
                <main className="w-full max-w-[335px] lg:max-w-4xl">
                    <Card className="group flex-col-reverse gap-0 py-0 lg:flex-row">
                        <CardContent className="flex-1 p-6 lg:px-20 lg:pt-14 lg:pb-10">
                            <p className="mb-6 text-lg font-semibold">{name}</p>

                            <h1 className="mb-1 font-medium">{t("Let's get started")}</h1>
                            <p className="mb-2 text-muted-foreground">
                                {t('With so many options available to you, we suggest you start with the following:')}
                            </p>

                            <ul className="mb-4 flex flex-col lg:mb-6">
                                <li className="relative flex items-center gap-4 py-2 before:absolute before:top-1/2 before:bottom-0 before:left-[0.4rem] before:border-l before:border-border">
                                    <TimelineDot />
                                    <span>
                                        <Sentence text={t('Read the :link', { link: LINK })}>
                                            <a
                                                href="https://laravel.com/rust/docs"
                                                target="_blank"
                                                rel="noreferrer"
                                                className={TEXT_LINK}
                                            >
                                                <span>{t('Documentation')}</span>
                                                <ArrowUpRightIcon className="size-3" />
                                            </a>
                                        </Sentence>
                                    </span>
                                </li>
                                <li className="relative flex items-center gap-4 py-2 before:absolute before:top-0 before:bottom-1/2 before:left-[0.4rem] before:border-l before:border-border">
                                    <TimelineDot />
                                    <span>
                                        <Sentence text={t('Explore :link', { link: LINK })}>
                                            <a
                                                href="https://laravel.com/rust"
                                                target="_blank"
                                                rel="noreferrer"
                                                className={TEXT_LINK}
                                            >
                                                <span>Laravel Rust</span>
                                                <ArrowUpRightIcon className="size-3" />
                                            </a>
                                        </Sentence>
                                    </span>
                                </li>
                            </ul>

                            <ul className="flex gap-3">
                                <li>
                                    <a
                                        href="https://cloud.laravel.com"
                                        target="_blank"
                                        rel="noreferrer"
                                        className={buttonVariants()}
                                    >
                                        {t('Deploy now')}
                                    </a>
                                </li>
                            </ul>

                            <p className="mt-6 text-muted-foreground lg:mt-8">Laravel Rust v{laravelVersion}</p>
                        </CardContent>

                        <div className="relative aspect-[335/364] w-full shrink-0 overflow-hidden lg:aspect-auto lg:w-[438px]">
                            <RustArtwork />
                            <div className="pointer-events-none absolute inset-x-0 bottom-0 z-20 h-14 bg-gradient-to-t from-black/35 via-black/10 to-transparent lg:inset-x-auto lg:inset-y-0 lg:left-0 lg:h-auto lg:w-16 lg:bg-gradient-to-r" />
                            <div className="pointer-events-none absolute inset-0 z-20 shadow-[inset_0px_0px_32px_rgba(0,0,0,0.28)] dark:shadow-[inset_0px_0px_32px_rgba(0,0,0,0.35)]" />
                        </div>
                    </Card>
                </main>
            </div>
        </div>
    );
}

function Sentence({ text, children }: { text: string; children: ReactNode }) {
    const [before, after] = text.split(LINK);

    return (
        <>
            {before}
            {children}
            {after}
        </>
    );
}

function TimelineDot() {
    return (
        <span className="relative bg-card py-1">
            <span className="flex size-3.5 items-center justify-center rounded-full border bg-background">
                <span className="size-1.5 rounded-full bg-border" />
            </span>
        </span>
    );
}
