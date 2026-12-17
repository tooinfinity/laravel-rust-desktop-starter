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

The desktop binary boots Laravel on an ephemeral loopback port and opens it in a native Tauri
window. The `desktop` feature gates the Tauri dependencies, the Tauri build script integration,
and the desktop entry point.

## Testing

```sh
npm run build
cargo test
cargo test --features desktop
```

`cargo test --features desktop` runs the headless embedded-server integration test in addition to
the regular application tests.
