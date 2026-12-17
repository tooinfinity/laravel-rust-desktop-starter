use std::path::Path;
use std::time::Duration;

use laravel_rust_tauri::{EmbeddedServer, ServerOptions, TauriError};
use reqwest::{Client, Method};

const SQLITE_FILE: &str = "notes.sqlite";

fn server_options(data_dir: &Path) -> ServerOptions {
    let mut options = ServerOptions::new(data_dir);
    options.sqlite = Some(SQLITE_FILE.to_owned());
    options.auto_migrate = true;
    options.init_logging = false;
    options
}

async fn start_server(data_dir: &Path) -> laravel_rust_tauri::Result<EmbeddedServer> {
    EmbeddedServer::start(server_options(data_dir), |_, _, _| app::configure()).await
}

fn client() -> Client {
    Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .expect("test HTTP client should build")
}

async fn inertia_page(client: &Client, server: &EmbeddedServer, path: &str) -> serde_json::Value {
    let url = format!("{}{path}", server.base_url());
    let mut version: Option<String> = None;

    for _ in 0..2 {
        let mut request = client
            .get(&url)
            .header("x-laravel-tauri-token", server.token().as_str())
            .header("x-inertia", "true");
        if let Some(version) = &version {
            request = request.header("x-inertia-version", version);
        }

        let response = request.send().await.expect("request should reach the embedded server");
        let status = response.status();

        if status == reqwest::StatusCode::CONFLICT {
            version = response
                .headers()
                .get("x-inertia-version")
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned);
            continue;
        }

        let body = response.text().await.expect("response body should be readable");
        assert!(status.is_success(), "GET {path} returned {status}: {body}");
        return serde_json::from_str(&body)
            .unwrap_or_else(|error| panic!("GET {path} should return Inertia JSON: {error}\n{body}"));
    }

    panic!("GET {path} should return an Inertia page after version negotiation");
}

async fn list_notes(client: &Client, server: &EmbeddedServer) -> Vec<serde_json::Value> {
    let page = inertia_page(client, server, "/notes").await;
    assert_eq!(page["component"], "Notes/Index");
    page["props"]["notes"]
        .as_array()
        .cloned()
        .expect("notes prop should be an array")
}

fn encode_form(fields: &[(&str, &str)]) -> String {
    fn encode(value: &str) -> String {
        let mut encoded = String::new();
        for byte in value.bytes() {
            match byte {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                    encoded.push(char::from(byte));
                }
                b' ' => encoded.push('+'),
                _ => encoded.push_str(&format!("%{byte:02X}")),
            }
        }
        encoded
    }

    fields
        .iter()
        .map(|(key, value)| format!("{}={}", encode(key), encode(value)))
        .collect::<Vec<_>>()
        .join("&")
}

async fn send_form(
    client: &Client,
    server: &EmbeddedServer,
    method: Method,
    path: &str,
    fields: Option<&[(&str, &str)]>,
) -> reqwest::Response {
    let request = client
        .request(method, format!("{}{path}", server.base_url()))
        .header("x-laravel-tauri-token", server.token().as_str())
        .header("origin", server.base_url())
        .header("sec-fetch-site", "same-origin");
    let request = match fields {
        Some(fields) => request
            .header("content-type", "application/x-www-form-urlencoded")
            .body(encode_form(fields)),
        None => request,
    };

    request.send().await.expect("request should reach the embedded server")
}

async fn create_note(client: &Client, server: &EmbeddedServer, title: &str, content: &str) -> String {
    let response = send_form(
        client,
        server,
        Method::POST,
        "/notes",
        Some(&[("title", title), ("content", content)]),
    )
    .await;
    let status = response.status();
    let location = response
        .headers()
        .get("location")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    assert!(status.is_redirection(), "creating a note returned {status}");
    assert!(
        location.ends_with("/notes"),
        "unexpected redirect location `{location}`"
    );

    list_notes(client, server)
        .await
        .into_iter()
        .find(|note| note["title"] == title)
        .and_then(|note| note["id"].as_str().map(str::to_owned))
        .unwrap_or_else(|| panic!("created note `{title}` should be listed"))
}

#[tokio::test]
async fn embedded_sqlite_creates_app_data_directories_and_migrates() {
    let temp = tempfile::tempdir().expect("temporary directory should be created");
    let data_dir = temp
        .path()
        .join("Application Support")
        .join("com.laravelrust.desktopstarter");

    let mut server = start_server(&data_dir)
        .await
        .expect("embedded server should start with a fresh SQLite database");

    assert_eq!(server.paths().data_dir, data_dir);
    assert_eq!(
        server.paths().sqlite_file.as_deref(),
        Some(data_dir.join(SQLITE_FILE).as_path())
    );
    assert!(data_dir.join("storage/app").is_dir());
    assert!(data_dir.join("storage/logs").is_dir());
    assert_eq!(server.paths().app_key_file, data_dir.join(".app_key"));
    assert!(data_dir.join(SQLITE_FILE).is_file());

    let sqlite_url = server.paths().sqlite_url().expect("SQLite URL should be configured");
    assert!(
        sqlite_url.contains("Application%20Support"),
        "path should be encoded: {sqlite_url}"
    );
    assert!(
        sqlite_url.ends_with("/notes.sqlite?mode=rwc"),
        "unexpected URL: {sqlite_url}"
    );

    let notes = list_notes(&client(), &server).await;
    assert!(notes.is_empty(), "a freshly migrated database should have no notes");

    server.shutdown(Duration::from_secs(5)).await;
}

#[tokio::test]
async fn embedded_sqlite_reports_unusable_data_directory() {
    let temp = tempfile::tempdir().expect("temporary directory should be created");
    let data_dir = temp.path().join("not-a-directory");
    std::fs::write(&data_dir, b"regular file").expect("test fixture should be written");

    let error = match start_server(&data_dir).await {
        Ok(mut server) => {
            server.shutdown(Duration::from_secs(5)).await;
            panic!("startup should fail when the data directory is a file");
        }
        Err(error) => error,
    };

    match error {
        TauriError::Storage { path, .. } => assert_eq!(path, data_dir),
        other => panic!("expected a storage error with the failing path, got {other:?}"),
    }
}

#[tokio::test]
async fn embedded_sqlite_reports_migration_failures() {
    let temp = tempfile::tempdir().expect("temporary directory should be created");
    let data_dir = temp.path().join("data");
    std::fs::create_dir_all(&data_dir).expect("data directory should be created");
    std::fs::write(data_dir.join(SQLITE_FILE), b"not a SQLite database").expect("fixture should be written");

    let error = match start_server(&data_dir).await {
        Ok(mut server) => {
            server.shutdown(Duration::from_secs(5)).await;
            panic!("startup should fail when migrations cannot run");
        }
        Err(error) => error,
    };

    match error {
        TauriError::MigrationFailed { exit_code, details } => {
            assert_ne!(exit_code, 0);
            assert!(
                !details.trim().is_empty(),
                "migration failure should include diagnostics"
            );
        }
        other => panic!("expected a migration failure, got {other:?}"),
    }
}

#[tokio::test]
async fn embedded_sqlite_persists_notes_across_restarts() {
    let temp = tempfile::tempdir().expect("temporary directory should be created");
    let data_dir = temp
        .path()
        .join("Application Data")
        .join("com.laravelrust.desktopstarter");
    let client = client();

    let mut server = start_server(&data_dir)
        .await
        .expect("first server start should migrate a fresh database");
    let edited_id = create_note(&client, &server, "Persistent note", "Written before restart").await;
    let deleted_id = create_note(&client, &server, "Delete me", "Not here after restart").await;

    let response = send_form(
        &client,
        &server,
        Method::PUT,
        &format!("/notes/{edited_id}"),
        Some(&[("title", "Edited note"), ("content", "Updated before restart")]),
    )
    .await;
    assert!(response.status().is_redirection(), "updating a note should redirect");

    let before_restart = list_notes(&client, &server).await;
    assert_eq!(before_restart.len(), 2);
    assert!(before_restart.iter().any(|note| {
        note["id"] == edited_id.as_str()
            && note["title"] == "Edited note"
            && note["content"] == "Updated before restart"
    }));
    server.shutdown(Duration::from_secs(5)).await;

    assert!(
        data_dir.join(SQLITE_FILE).is_file(),
        "database should remain in the app-data directory"
    );

    let mut server = start_server(&data_dir)
        .await
        .expect("second server start should reuse the SQLite database and rerun migrations safely");
    assert_eq!(list_notes(&client, &server).await, before_restart);

    let response = send_form(&client, &server, Method::DELETE, &format!("/notes/{deleted_id}"), None).await;
    assert!(response.status().is_redirection(), "deleting a note should redirect");

    let after_delete = list_notes(&client, &server).await;
    assert_eq!(after_delete.len(), 1);
    assert_eq!(after_delete[0]["id"], edited_id.as_str());
    assert_eq!(after_delete[0]["title"], "Edited note");
    server.shutdown(Duration::from_secs(5)).await;

    let mut server = start_server(&data_dir)
        .await
        .expect("third server start should reuse the SQLite database");
    assert_eq!(list_notes(&client, &server).await, after_delete);
    server.shutdown(Duration::from_secs(5)).await;
}
