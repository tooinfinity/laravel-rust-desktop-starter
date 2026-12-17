use std::time::Duration;

use laravel_rust_tauri::{EmbeddedServer, ServerOptions};

/// Exercises the same [`EmbeddedServer`] that [`Desktop::run`](laravel_rust_tauri::Desktop::run)
/// boots inside the Tauri process: Laravel starts, the loopback guard protects it, the Inertia
/// root page and its built Vite assets are served over the bound loopback port, and the server
/// shuts down cleanly — all without opening a WebView.
#[tokio::test]
async fn embedded_server_guards_serves_inertia_and_shuts_down() {
    let data_dir = tempfile::tempdir().expect("temporary data directory should be created");
    let mut server = EmbeddedServer::start(ServerOptions::new(data_dir.path()), |_base_url, _token, _paths| {
        app::configure()
    })
    .await
    .expect("embedded Laravel server should boot");

    let port = server.port();
    let base_url = server.base_url().to_owned();
    let token = server.token().as_str().to_owned();
    let client = reqwest::Client::new();

    let authed = |path: &str| {
        client
            .get(format!("{base_url}{path}"))
            .header("x-laravel-tauri-token", &token)
    };

    // Unauthenticated requests are rejected by the loopback guard.
    let unauth = client
        .get(format!("{base_url}/api/version"))
        .send()
        .await
        .expect("request should reach the server");
    assert_eq!(unauth.status(), reqwest::StatusCode::FORBIDDEN);

    // The API route responds with Laravel's version when authenticated.
    let version = authed("/api/version")
        .send()
        .await
        .expect("version route should respond");
    assert!(version.status().is_success(), "version route should respond");
    let body: serde_json::Value = version.json().await.expect("valid JSON");
    assert_eq!(
        body.get("laravel"),
        Some(&serde_json::Value::String(laravel::VERSION.to_string()))
    );

    // The root route renders the Inertia layout (app.html) with Vite asset tags.
    let root = authed("/").send().await.expect("root should respond");
    assert!(root.status().is_success(), "root should respond");
    let root_body = root.text().await.expect("root body is text");
    assert!(root_body.contains("<script"), "root should include a script tag");
    assert!(
        root_body.contains("build/assets"),
        "root should reference built assets:\n{root_body}"
    );

    // A built entry asset is served from the public directory.
    let manifest: serde_json::Value = serde_json::from_str(
        &tokio::fs::read_to_string("public/build/manifest.json")
            .await
            .expect("build manifest should exist"),
    )
    .expect("manifest should be valid JSON");
    let app_asset = manifest["resources/js/app.tsx"]["file"]
        .as_str()
        .expect("app entry asset should be listed");
    let asset = authed(&format!("/build/{app_asset}"))
        .send()
        .await
        .expect("asset should respond");
    assert!(asset.status().is_success(), "built asset should be served");

    // Clean shutdown, then the port should no longer accept connections.
    server.shutdown(Duration::from_secs(5)).await;

    let connect = tokio::net::TcpStream::connect(format!("127.0.0.1:{port}")).await;
    assert!(connect.is_err(), "port should be closed after shutdown");
}
