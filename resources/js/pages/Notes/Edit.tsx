import { Head, Link, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

interface Note {
    id: string;
    title: string;
    content: string | null;
}

interface Props {
    note: Note;
}

export default function Edit({ note }: Props) {
    const { data, setData, put, processing, errors } = useForm({
        title: note.title,
        content: note.content ?? '',
    });

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        put(`/notes/${note.id}`);
    }

    function destroy() {
        router.delete(`/notes/${note.id}`);
    }

    return (
        <>
            <Head title={`Edit ${note.title}`} />

            <div className="min-h-screen bg-[#FDFDFC] px-6 py-10 text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
                <main className="mx-auto flex max-w-3xl flex-col gap-8">
                    <header className="flex items-center justify-between gap-4">
                        <h1 className="text-2xl font-medium">Edit note</h1>
                        <Link href="/notes" className="text-sm underline underline-offset-4">
                            Back to notes
                        </Link>
                    </header>

                    <form
                        onSubmit={submit}
                        className="flex flex-col gap-4 rounded-lg border border-[#1b1b18]/10 bg-white p-5 dark:border-[#3E3E3A] dark:bg-[#161615]"
                    >
                        <div className="flex flex-col gap-1">
                            <label htmlFor="title" className="text-sm">
                                Title
                            </label>
                            <input
                                id="title"
                                type="text"
                                value={data.title}
                                onChange={(event) => setData('title', event.target.value)}
                                className="rounded-md border border-[#1b1b18]/15 bg-transparent px-3 py-2 text-sm outline-none focus:border-[#1b1b18]/40 dark:border-[#3E3E3A] dark:focus:border-[#EDEDEC]/40"
                            />
                            {errors.title && <p className="text-sm text-red-600 dark:text-red-400">{errors.title}</p>}
                        </div>

                        <div className="flex flex-col gap-1">
                            <label htmlFor="content" className="text-sm">
                                Content
                            </label>
                            <textarea
                                id="content"
                                rows={6}
                                value={data.content}
                                onChange={(event) => setData('content', event.target.value)}
                                className="rounded-md border border-[#1b1b18]/15 bg-transparent px-3 py-2 text-sm outline-none focus:border-[#1b1b18]/40 dark:border-[#3E3E3A] dark:focus:border-[#EDEDEC]/40"
                            />
                            {errors.content && (
                                <p className="text-sm text-red-600 dark:text-red-400">{errors.content}</p>
                            )}
                        </div>

                        <div className="flex items-center gap-4">
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-sm border border-black bg-[#1b1b18] px-4 py-1.5 text-sm text-white hover:bg-black disabled:opacity-60 dark:border-[#eeeeec] dark:bg-[#eeeeec] dark:text-[#1C1C1A] dark:hover:bg-white"
                            >
                                {processing ? 'Saving...' : 'Save changes'}
                            </button>
                            <button
                                type="button"
                                onClick={destroy}
                                className="text-sm text-red-600 underline underline-offset-4 dark:text-red-400"
                            >
                                Delete note
                            </button>
                        </div>
                    </form>
                </main>
            </div>
        </>
    );
}
