import { Head, Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

type DialogAction = 'open' | 'save';

interface DialogResult {
    action: DialogAction;
    outcome: 'selected' | 'cancelled' | 'failed';
    paths?: string[];
    message?: string;
}

export default function Index() {
    const result = usePage().flash.dialogResult as DialogResult | undefined;
    const [pending, setPending] = useState<DialogAction | null>(null);

    function run(action: DialogAction) {
        if (pending) {
            return;
        }

        setPending(action);
        router.post(
            `/dialogs/${action}`,
            {},
            {
                preserveScroll: true,
                onFinish: () => setPending(null),
            },
        );
    }

    return (
        <>
            <Head title="File dialogs" />

            <div className="min-h-screen bg-[#FDFDFC] px-6 py-10 text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
                <main className="mx-auto flex max-w-3xl flex-col gap-8">
                    <header className="flex items-center justify-between gap-4">
                        <div>
                            <h1 className="text-2xl font-medium">File dialogs</h1>
                            <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">
                                Native open and save dialogs handled by Laravel through Tauri.
                            </p>
                        </div>
                        <Link href="/" className="text-sm underline underline-offset-4">
                            Home
                        </Link>
                    </header>

                    <section className="flex flex-col gap-4 rounded-lg border border-[#1b1b18]/10 bg-white p-5 dark:border-[#3E3E3A] dark:bg-[#161615]">
                        <h2 className="font-medium">Actions</h2>
                        <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">
                            Open one or more Markdown or text files, or choose a destination for a Markdown export.
                            Cancelling the native dialog is reported normally.
                        </p>

                        <div className="flex flex-wrap gap-3">
                            <button
                                type="button"
                                onClick={() => run('open')}
                                disabled={pending !== null}
                                className="rounded-sm border border-black bg-[#1b1b18] px-4 py-1.5 text-sm text-white hover:bg-black disabled:opacity-60 dark:border-[#eeeeec] dark:bg-[#eeeeec] dark:text-[#1C1C1A] dark:hover:bg-white"
                            >
                                {pending === 'open' ? 'Waiting for dialog...' : 'Open files'}
                            </button>
                            <button
                                type="button"
                                onClick={() => run('save')}
                                disabled={pending !== null}
                                className="rounded-sm border border-black/15 px-4 py-1.5 text-sm hover:border-black/40 disabled:opacity-60 dark:border-[#eeeeec]/20 dark:hover:border-[#eeeeec]/50"
                            >
                                {pending === 'save' ? 'Waiting for dialog...' : 'Save file'}
                            </button>
                        </div>
                    </section>

                    {result && (
                        <section className="flex flex-col gap-3 rounded-lg border border-[#1b1b18]/10 bg-white p-5 dark:border-[#3E3E3A] dark:bg-[#161615]">
                            <h2 className="font-medium">Last result</h2>

                            {result.outcome === 'selected' && result.paths && (
                                <>
                                    <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">
                                        {result.action === 'open' ? 'Selected files' : 'Save destination'}
                                    </p>
                                    <ul className="flex flex-col gap-1">
                                        {result.paths.map((path) => (
                                            <li key={path} className="font-mono text-sm break-all">
                                                {path}
                                            </li>
                                        ))}
                                    </ul>
                                </>
                            )}

                            {result.outcome === 'cancelled' && (
                                <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">
                                    Dialog cancelled. No path was selected.
                                </p>
                            )}

                            {result.outcome === 'failed' && (
                                <p className="text-sm text-red-600 dark:text-red-400">
                                    {result.message ?? 'The file dialog could not be completed. Please try again.'}
                                </p>
                            )}
                        </section>
                    )}
                </main>
            </div>
        </>
    );
}
