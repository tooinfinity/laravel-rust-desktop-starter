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
do not depend on GTK or WebKitGTK.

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

## Testing

```sh
npm run build
cargo test
cargo test --features desktop
```

`cargo test` runs the server-mode tests, including notes CRUD/validation/Inertia tests and a check
that the server database configuration remains environment-driven PostgreSQL. `cargo test
--features desktop` adds the headless embedded-server regression test and the desktop SQLite tests
in `tests/desktop_sqlite.rs`, which use isolated temporary app-data directories to verify directory
creation and URL encoding, fresh and repeated migration, CRUD across a real SQLite file and server
restarts, and surfaced storage/migration startup errors.

Run the same lint checks as CI with:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo clippy --all-targets --features desktop -- -D warnings
npm run types:check
npm run check
```
