# Laravel Rust desktop starter (Tauri)

A Laravel for Rust starter with an Inertia + React frontend that can run either as a regular
web server/queue worker or as an embedded Tauri v2 desktop application.

## Prerequisites

- Rust 1.99+
- Node.js `^22.18.0 || ^24.11.0 || >=26.0.0`
- PostgreSQL and Redis for the default development environment

### Linux desktop dependencies

Building the desktop binary requires Tauri v2's Linux system dependencies, including GTK 3 and
WebKitGTK. On Debian/Ubuntu, install:

```sh
sudo apt-get install libglib2.0-dev libgtk-3-dev libsoup-3.0-dev libssl-dev \
    javascriptcoregtk-4.1-dev webkit2gtk-4.1-dev
```

On systems that only ship WebKitGTK 4.1 (such as Ubuntu 26.04), Tauri's Linux backend still
looks for the `webkit2gtk-4.0` pkg-config package. Create a compatibility alias and add it to
`PKG_CONFIG_PATH`:

```sh
mkdir -p "$HOME/.local/share/pkgconfig"
cat > "$HOME/.local/share/pkgconfig/webkit2gtk-4.0.pc" <<EOF
Name: webkit2gtk-4.0
Description: WebKitGTK web content engine (compat alias for 4.1)
Version: $(pkg-config --modversion webkit2gtk-4.1)
Requires: webkit2gtk-web-extension-4.1 javascriptcoregtk-4.1
Libs: -lwebkit2gtk-4.1
Cflags: -I/usr/include/webkit2gtk-4.1 -I/usr/include/webkitgtk-4.1
EOF
export PKG_CONFIG_PATH="$HOME/.local/share/pkgconfig:${PKG_CONFIG_PATH:-}"
```

Add the `export PKG_CONFIG_PATH=...` line to your shell profile if you want desktop builds to
find the alias in future shells.

These libraries are only needed when the `desktop` Cargo feature is enabled. Server-only builds
do not depend on GTK or WebKitGTK. Native file dialogs use the already-enabled `tauri-plugin-dialog`
crate and require no additional system packages beyond this GTK 3 stack on Linux (macOS and Windows
use their native dialogs).

## Setup

Install frontend dependencies and build the Vite assets:

```sh
npm install
npm run build
```

## Running the server

Server mode is the default and does not enable any desktop dependencies:

```sh
npm run dev
```

Or run the server and queue worker directly:

```sh
cargo run --bin laravel-rust-desktop-starter
cargo run --bin laravel-rust-desktop-starter -- queue:work
```

## Running the desktop app

Build the frontend assets first, then launch the desktop binary with the `desktop` feature:

```sh
npm run build
cargo run --features desktop --bin desktop
```

The desktop binary boots Laravel on an ephemeral loopback port, serves the application from the
embedded HTTP server, and opens a native Tauri window directly on `/notes`. The `desktop` feature
gates the Tauri dependencies, the Tauri build script integration, the desktop entry point, and the
runtime's SQLite support.

### Desktop database and app data

`src/bin/desktop.rs` configures desktop persistence with the embedded Tauri runtime:

```rust
Desktop::new(app::configure)
    .sqlite("notes.sqlite")
    .auto_migrate(true)
    .start_path("/notes")
```

At startup the runtime resolves Tauri's `app.path().app_data_dir()` using the configured identifier
`com.laravelrust.desktopstarter`, creates the application storage directories, generates and
persists `.app_key` when no `APP_KEY` is supplied, and points Laravel at
`<app_data_dir>/notes.sqlite` through a percent-encoded `sqlite://...?mode=rwc` URL. It overrides
`DB_CONNECTION=sqlite` and `DATABASE_URL` for the desktop process. The server binary and its `.env`
configuration are unchanged: server mode continues to use the environment-driven PostgreSQL and
Redis configuration. There is no automatic in-memory fallback.

Per-platform app-data locations:

| Platform | App-data directory |
| --- | --- |
| Linux | `$XDG_DATA_HOME/com.laravelrust.desktopstarter` (or `~/.local/share/com.laravelrust.desktopstarter`) |
| macOS | `~/Library/Application Support/com.laravelrust.desktopstarter` |
| Windows | `%APPDATA%\com.laravelrust.desktopstarter` |

Files created inside that directory:

- `notes.sqlite` — the local SQLite database (plus any SQLite journal/WAL files beside it).
- `.app_key` — a persisted desktop `APP_KEY` created on first launch when the environment does not
  already provide one.
- `storage/app/` — application storage.
- `storage/logs/` — log directory.

### Migrations and the notes demo

Migrations live in `database/migrations/`. With `auto_migrate(true)`, every desktop launch runs
pending migrations (`migrate --force`) after Laravel boots and before the window opens. A fresh
data directory gets all schema tables, including `notes` from
`0001_01_01_000003_create_notes_table.rs`; later launches reuse the same SQLite file and apply only
new pending migrations.

The notes demo at `/notes` lists saved notes and supports creating, editing, and deleting them.
The welcome page at `/` links to it. Notes are stored as UUID-keyed rows with a required title,
optional content, and timestamps, and remain available after restarting the desktop app because
they are written to the same SQLite file in the app-data directory.

### Native file dialogs

Desktop builds expose a minimal demo at `/dialogs`, linked from the welcome page only when the
`desktop` feature is enabled. The page has two actions backed by Laravel handlers in
`src/http/handlers/dialogs.rs`:

- **Open files** (`POST /dialogs/open`) calls `.pick_files()` with Markdown and text filters and
  displays the selected paths.
- **Save file** (`POST /dialogs/save`) calls `.save_file()` with the suggested name
  `notes-export.md` and the same filters, then displays the chosen destination path.

The demo does not read, write, or manage files. Dialog options are fixed server-side; request
payloads cannot change filters, directories, or file names. Handlers inject `Tauri` from
`laravel-rust-tauri` and use its existing async dialog builder:

```rust
use laravel::container::Inject;
use laravel_rust_tauri::Tauri;

pub async fn open(tauri: Inject<Tauri>) -> laravel::Result<()> {
    let paths = tauri
        .dialog()
        .file()
        .title("Open files")
        .filter("Markdown", &["md", "markdown"])
        .filter("Text", &["txt"])
        .pick_files()
        .await?;

    match paths {
        Some(paths) => { /* use selected paths */ }
        None => { /* user cancelled */ }
    }
    Ok(())
}

pub async fn save(tauri: Inject<Tauri>) -> laravel::Result<()> {
    let destination = tauri
        .dialog()
        .file()
        .title("Save file")
        .directory("/some/initial/dir") // optional
        .file_name("notes-export.md")
        .filter("Markdown", &["md", "markdown"])
        .save_file()
        .await?;

    let _ = destination; // Some(PathBuf) when selected, None when cancelled
    Ok(())
}
```

Builder options are `.title(...)`, `.directory(...)` (initial directory), `.file_name(...)`
(suggested save name), and repeatable `.filter(name, &["md", "txt"])` entries (extensions without
a leading dot). Operations are `.pick_file()`, `.pick_files()`, `.pick_folder()`, and
`.save_file()`.

- `Ok(Some(path))` / `Ok(Some(paths))`: the user selected a path or paths.
- `Ok(None)`: the user cancelled the dialog. Cancellation is not an error; the demo reports it as
  `cancelled`.
- `Err(TauriError::NotRunning { .. })`: the call had no live desktop runtime (for example, a
  detached handle or server-mode usage).
- `Err(TauriError::FeatureDisabled { .. })`: the `dialog` Cargo feature was not enabled. The
  starter's `desktop` feature enables `laravel-rust-tauri/dialog` explicitly.
- `Err(TauriError::Dialog(..))`: the dialog could not complete or returned a path that is not a
  local file. Handlers log the error internally and return a generic `failed` result to the
  frontend; raw error details are never flashed or rendered.

Selected paths are serialized as UTF-8 strings for the Inertia page. If a selected path is not
valid UTF-8, the handler logs a warning and reports a generic failure instead of silently dropping
or mangling the path.

Startup failures — an unusable app-data directory, failure to persist the app key, Laravel
startup/boot errors, or migration failures — are returned with full error details. The desktop
binary prints the error to stderr and exits with a nonzero status before opening a window; it does
not show a native error dialog.

### Desktop limitations

- Desktop persistence is local, single-process SQLite. Multi-instance synchronization, cloud sync,
  encryption, and backup/restore are not included.
- Desktop mode overrides the database connection and runtime values such as `APP_URL` and
  `SESSION_SECURE_COOKIE`; other settings still come from `.env` or the process environment.
- The frontend assets must be built with `npm run build` before launching the desktop binary.
- Startup errors are reported on stderr rather than through a GUI dialog.
- Native file dialogs and the `/dialogs` demo routes are desktop-only. In server mode the routes
  are not registered (they return 404), the welcome page has no file-dialogs link, and the Tauri
  dependencies are not compiled.
- Dialog filters, initial directories, and save extension behavior are handled by each platform's
  native picker and may look or behave slightly differently across Linux, macOS, and Windows.

## Testing

```sh
npm run build
cargo test
cargo test --features desktop
```

`cargo test` runs the server-mode tests, including notes CRUD/validation/Inertia tests, a check
that the server database configuration remains environment-driven PostgreSQL, and a regression
check that the `/dialogs` routes return 404 without the `desktop` feature. `cargo test
--features desktop` adds the headless embedded-server regression test and the desktop SQLite tests
in `tests/desktop_sqlite.rs`, which use isolated temporary app-data directories to verify directory
creation and URL encoding, fresh and repeated migration, CRUD across a real SQLite file and server
restarts, and surfaced storage/migration startup errors.

`tests/dialogs.rs` (desktop feature only) uses `TauriFake` to verify the desktop dialog demo
without opening a native window: the `/dialogs` page and desktop-only welcome link, open and save
success with path serialization, recorded dialog options (title, suggested filename, and filters),
ignore of request-supplied dialog options, cancellation outcomes, generic failure mapping without
leaking internal errors, non-UTF-8 path failures on Unix, and the detached-handle failure path.

These automated tests do not exercise the native OS pickers. Before claiming release readiness,
manually smoke-test a real desktop build on Linux, macOS, and Windows:

1. Launch the desktop app, confirm the welcome page links to `/dialogs`, and open the page.
2. Open files with the filters, select multiple files (including spaces and non-ASCII characters),
   and confirm the displayed paths match the selection.
3. Cancel both open and save dialogs and confirm the page reports cancellation, not failure.
4. Confirm the save dialog suggests `notes-export.md` with the filters and displays the chosen
   destination path.
5. Confirm buttons are disabled while a dialog is open and that server mode still returns 404 for
   `/dialogs` without showing the dialogs link. On Linux, optionally select a non-UTF-8 filename and
   confirm the generic failure message and server-side log entry.

Run the same lint checks as CI with:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo clippy --all-targets --features desktop -- -D warnings
npm run types:check
npm run check
```
