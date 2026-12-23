import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { useTranslation } from '../lang';
import type { SharedProps } from '../types';
import { RustArtwork } from '../welcome/artwork';

// Where a sentence takes its link, so that each language can put the link where it belongs.
const LINK = '\u0000';

interface Props {
    laravelVersion: string;
}

export default function Welcome({ laravelVersion }: Props) {
    const { t } = useTranslation();
    const { name } = usePage<SharedProps>().props;

    return (
        <div className="flex min-h-screen flex-col items-center bg-[#FDFDFC] p-6 text-[#1b1b18] lg:justify-center lg:p-8 dark:bg-[#0a0a0a]">
            <div className="flex w-full items-center justify-center opacity-100 transition-opacity duration-750 lg:grow starting:opacity-0">
                <main className="group flex w-full max-w-[335px] flex-col-reverse rounded-lg shadow-[0px_1px_2px_rgba(0,0,0,0.04),0px_12px_32px_-12px_rgba(0,0,0,0.1)] lg:max-w-4xl lg:flex-row dark:shadow-none">
                    <div className="relative z-10 flex-1 rounded-br-lg rounded-bl-lg bg-white p-6 pb-6 text-[13px] leading-[20px] shadow-[inset_0px_0px_0px_1px_rgba(26,26,0,0.16)] lg:rounded-tl-lg lg:rounded-br-none lg:px-20 lg:pt-14 lg:pb-10 dark:bg-[#161615] dark:text-[#EDEDEC] dark:shadow-[inset_0px_0px_0px_1px_#fffaed2d]">
                        <p className="mb-6 text-lg font-semibold text-zinc-900 dark:text-[#EDEDEC]">{name}</p>

                        <h1 className="mb-1 font-medium">{t("Let's get started")}</h1>
                        <p className="mb-2 text-[#706f6c] dark:text-[#A1A09A]">
                            {t('With so many options available to you, we suggest you start with the following:')}
                        </p>

                        <ul className="mb-4 flex flex-col lg:mb-6">
                            <li className="relative flex items-center gap-4 py-2 before:absolute before:top-1/2 before:bottom-0 before:left-[0.4rem] before:border-l before:border-[#e3e3e0] dark:before:border-[#3E3E3A]">
                                <TimelineDot />
                                <span>
                                    <Sentence text={t('Read the :link', { link: LINK })}>
                                        <a
                                            href="https://laravel.com/rust/docs"
                                            target="_blank"
                                            rel="noreferrer"
                                            className="inline-flex items-center space-x-1 font-medium text-zinc-900 underline underline-offset-4 hover:text-black dark:text-[#EDEDEC] dark:hover:text-white"
                                        >
                                            <span>{t('Documentation')}</span>
                                            <ArrowIcon />
                                        </a>
                                    </Sentence>
                                </span>
                            </li>
                            <li className="relative flex items-center gap-4 py-2 before:absolute before:top-0 before:bottom-1/2 before:left-[0.4rem] before:border-l before:border-[#e3e3e0] dark:before:border-[#3E3E3A]">
                                <TimelineDot />
                                <span>
                                    <Sentence text={t('Explore :link', { link: LINK })}>
                                        <a
                                            href="https://laravel.com/rust"
                                            target="_blank"
                                            rel="noreferrer"
                                            className="inline-flex items-center space-x-1 font-medium text-zinc-900 underline underline-offset-4 hover:text-black dark:text-[#EDEDEC] dark:hover:text-white"
                                        >
                                            <span>Laravel Rust</span>
                                            <ArrowIcon />
                                        </a>
                                    </Sentence>
                                </span>
                            </li>
                        </ul>

                        <ul className="flex gap-3 text-sm leading-normal">
                            <li>
                                <a
                                    href="https://cloud.laravel.com"
                                    target="_blank"
                                    rel="noreferrer"
                                    className="inline-block rounded-sm border border-black bg-[#1b1b18] px-5 py-1.5 text-sm leading-normal text-white hover:border-black hover:bg-black dark:border-[#eeeeec] dark:bg-[#eeeeec] dark:text-[#1C1C1A] dark:hover:border-white dark:hover:bg-white"
                                >
                                    {t('Deploy now')}
                                </a>
                            </li>
                        </ul>

                        <p className="mt-6 text-[#706f6c] lg:mt-8 dark:text-[#A1A09A]">
                            Laravel Rust v{laravelVersion}
                        </p>
                    </div>

                    <div className="relative -mb-px aspect-[335/364] w-full shrink-0 overflow-hidden rounded-t-lg lg:mb-0 lg:-ml-px lg:aspect-auto lg:w-[438px] lg:rounded-t-none lg:rounded-r-lg">
                        <RustArtwork />
                        <div className="pointer-events-none absolute inset-x-0 bottom-0 z-20 h-14 bg-gradient-to-t from-black/35 via-black/10 to-transparent lg:inset-x-auto lg:inset-y-0 lg:left-0 lg:h-auto lg:w-16 lg:bg-gradient-to-r" />
                        <div className="pointer-events-none absolute inset-0 z-20 rounded-t-lg shadow-[inset_0px_0px_0px_1px_rgba(26,26,0,0.16),inset_0px_0px_32px_rgba(0,0,0,0.28)] lg:rounded-t-none lg:rounded-r-lg dark:shadow-[inset_0px_0px_0px_1px_#fffaed2d,inset_0px_0px_32px_rgba(0,0,0,0.35)]" />
                    </div>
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
        <span className="relative bg-white py-1 dark:bg-[#161615]">
            <span className="flex h-3.5 w-3.5 items-center justify-center rounded-full border border-[#e3e3e0] bg-[#FDFDFC] shadow-[0px_0px_1px_0px_rgba(0,0,0,0.03),0px_1px_2px_0px_rgba(0,0,0,0.06)] dark:border-[#3E3E3A] dark:bg-[#161615]">
                <span className="h-1.5 w-1.5 rounded-full bg-[#dbdbd7] dark:bg-[#3E3E3A]" />
            </span>
        </span>
    );
}

function ArrowIcon() {
    return (
        <svg
            width="10"
            height="11"
            viewBox="0 0 10 11"
            fill="none"
            xmlns="http://www.w3.org/2000/svg"
            className="h-2.5 w-2.5"
        >
            <path d="M7.70833 6.95834V2.79167H3.54167M2.5 8L7.5 3.00001" stroke="currentColor" strokeLinecap="square" />
        </svg>
    );
}
