import { Head, Link, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

interface Note {
    id: string;
    title: string;
    content: string | null;
}

interface Props {
    notes: Note[];
}

export default function Index({ notes }: Props) {
    const { data, setData, post, processing, errors, reset } = useForm({
        title: '',
        content: '',
    });

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        post('/notes', {
            preserveScroll: true,
            onSuccess: () => reset(),
        });
    }

    function destroy(note: Note) {
        router.delete(`/notes/${note.id}`, { preserveScroll: true });
    }

    return (
        <>
            <Head title="Notes" />

            <div className="min-h-screen bg-[#FDFDFC] px-6 py-10 text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
                <main className="mx-auto flex max-w-3xl flex-col gap-8">
                    <header className="flex items-center justify-between gap-4">
                        <div>
                            <h1 className="text-2xl font-medium">Notes</h1>
                            <p className="text-sm text-[#706f6c] dark:text-[#A1A09A]">
                                Stored in the local SQLite database.
                            </p>
                        </div>
                        <Link href="/" className="text-sm underline underline-offset-4">
                            Home
                        </Link>
                    </header>

                    <form
                        onSubmit={submit}
                        className="flex flex-col gap-4 rounded-lg border border-[#1b1b18]/10 bg-white p-5 dark:border-[#3E3E3A] dark:bg-[#161615]"
                    >
                        <h2 className="font-medium">New note</h2>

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
                                rows={3}
                                value={data.content}
                                onChange={(event) => setData('content', event.target.value)}
                                className="rounded-md border border-[#1b1b18]/15 bg-transparent px-3 py-2 text-sm outline-none focus:border-[#1b1b18]/40 dark:border-[#3E3E3A] dark:focus:border-[#EDEDEC]/40"
                            />
                            {errors.content && (
                                <p className="text-sm text-red-600 dark:text-red-400">{errors.content}</p>
                            )}
                        </div>

                        <div>
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-sm border border-black bg-[#1b1b18] px-4 py-1.5 text-sm text-white hover:bg-black disabled:opacity-60 dark:border-[#eeeeec] dark:bg-[#eeeeec] dark:text-[#1C1C1A] dark:hover:bg-white"
                            >
                                {processing ? 'Saving...' : 'Create note'}
                            </button>
                        </div>
                    </form>

                    <section className="flex flex-col gap-3">
                        <h2 className="font-medium">Saved notes</h2>

                        {notes.length === 0 ? (
                            <p className="rounded-lg border border-dashed border-[#1b1b18]/15 p-5 text-sm text-[#706f6c] dark:border-[#3E3E3A] dark:text-[#A1A09A]">
                                No notes yet. Create one above to verify persistence across restarts.
                            </p>
                        ) : (
                            <ul className="flex flex-col gap-3">
                                {notes.map((note) => (
                                    <li
                                        key={note.id}
                                        className="flex items-start justify-between gap-4 rounded-lg border border-[#1b1b18]/10 bg-white p-5 dark:border-[#3E3E3A] dark:bg-[#161615]"
                                    >
                                        <div className="min-w-0">
                                            <h3 className="font-medium">{note.title}</h3>
                                            {note.content && (
                                                <p className="mt-1 text-sm whitespace-pre-wrap text-[#706f6c] dark:text-[#A1A09A]">
                                                    {note.content}
                                                </p>
                                            )}
                                        </div>
                                        <div className="flex shrink-0 items-center gap-3 text-sm">
                                            <Link
                                                href={`/notes/${note.id}/edit`}
                                                className="underline underline-offset-4"
                                            >
                                                Edit
                                            </Link>
                                            <button
                                                type="button"
                                                onClick={() => destroy(note)}
                                                className="text-red-600 underline underline-offset-4 dark:text-red-400"
                                            >
                                                Delete
                                            </button>
                                        </div>
                                    </li>
                                ))}
                            </ul>
                        )}
                    </section>
                </main>
            </div>
        </>
    );
}
