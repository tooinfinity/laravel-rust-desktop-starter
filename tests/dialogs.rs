use std::path::PathBuf;

use laravel::testing::prelude::*;
use laravel_rust_tauri::testing::{ApplicationBuilderExt as _, RecordedDialog, TauriFake};

const FAILURE_MESSAGE: &str = "The file dialog could not be completed. Please try again.";

fn app_with_fake(fake: &TauriFake) -> Application {
    app::testing::configure().with_tauri_fake(fake).create()
}

fn expected_filters() -> Vec<(String, Vec<String>)> {
    vec![
        ("Markdown".to_owned(), vec!["md".to_owned(), "markdown".to_owned()]),
        ("Text".to_owned(), vec!["txt".to_owned()]),
    ]
}

#[tokio::test]
async fn dialogs_page_and_welcome_link_render_in_desktop_mode() {
    let fake = TauriFake::new();
    let app = app_with_fake(&fake);

    app.get("/dialogs")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dialogs/Index");

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Welcome")
        .equals("desktop", true);
}

#[tokio::test]
async fn open_dialog_returns_selected_paths_and_records_fixed_options() {
    let fake = TauriFake::new();
    let selected = vec![
        PathBuf::from("/tmp/First File.md"),
        PathBuf::from("/tmp/Café notes.txt"),
    ];
    fake.script_open_files(Some(selected.clone()));

    let app = app_with_fake(&fake);
    app.post("/dialogs/open")
        .form([("directory", "/etc"), ("filter", "exe"), ("file_name", "other.bin")])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dialogs/Index")
        .flash("dialogResult.action", "open")
        .flash("dialogResult.outcome", "selected")
        .flash(
            "dialogResult.paths",
            json!(["/tmp/First File.md", "/tmp/Café notes.txt"]),
        )
        .missing_flash("dialogResult.message");

    let dialogs = fake.dialogs();
    let RecordedDialog::OpenFiles {
        options,
        selected: recorded,
    } = &dialogs[0]
    else {
        panic!("expected an open-files dialog request, got: {dialogs:?}");
    };
    assert_eq!(options.title.as_deref(), Some("Open files"));
    assert_eq!(options.directory, None);
    assert_eq!(options.file_name, None);
    assert_eq!(options.filters, expected_filters());
    assert_eq!(recorded.as_deref(), Some(selected.as_slice()));
}

#[tokio::test]
async fn save_dialog_returns_destination_and_records_suggested_name_and_filters() {
    let fake = TauriFake::new();
    let destination = PathBuf::from("/tmp/export notes.md");
    fake.script_save_file(Some(destination.clone()));

    let app = app_with_fake(&fake);
    app.post("/dialogs/save")
        .form([("file_name", "other.bin"), ("directory", "/etc")])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dialogs/Index")
        .flash("dialogResult.action", "save")
        .flash("dialogResult.outcome", "selected")
        .flash("dialogResult.paths", json!(["/tmp/export notes.md"]))
        .missing_flash("dialogResult.message");

    let dialogs = fake.dialogs();
    let RecordedDialog::SaveFile { options, selected } = &dialogs[0] else {
        panic!("expected a save-file dialog request, got: {dialogs:?}");
    };
    assert_eq!(options.title.as_deref(), Some("Save file"));
    assert_eq!(options.directory, None);
    assert_eq!(options.file_name.as_deref(), Some("notes-export.md"));
    assert_eq!(options.filters, expected_filters());
    assert_eq!(selected.as_deref(), Some(destination.as_path()));
}

#[tokio::test]
async fn open_and_save_cancellation_are_reported_as_cancelled() {
    let fake = TauriFake::new();
    fake.script_open_files(None);
    fake.script_save_file(None);

    let app = app_with_fake(&fake);

    app.post("/dialogs/open")
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .flash("dialogResult.action", "open")
        .flash("dialogResult.outcome", "cancelled")
        .missing_flash("dialogResult.paths")
        .missing_flash("dialogResult.message");

    app.post("/dialogs/save")
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .flash("dialogResult.action", "save")
        .flash("dialogResult.outcome", "cancelled")
        .missing_flash("dialogResult.paths")
        .missing_flash("dialogResult.message");

    let dialogs = fake.dialogs();
    assert!(
        dialogs.iter().all(|dialog| match dialog {
            RecordedDialog::OpenFiles { selected, .. } => selected.is_none(),
            RecordedDialog::SaveFile { selected, .. } => selected.is_none(),
            _ => true,
        }),
        "both cancellations should be recorded without a selection: {dialogs:?}"
    );
}

#[tokio::test]
async fn dialog_failures_are_generic_and_do_not_leak_internal_errors() {
    let fake = TauriFake::new();
    fake.script_open_files_error("internal open failure: secret-token");
    fake.script_save_file_error("internal save failure: secret-token");

    let app = app_with_fake(&fake);

    for (path, action) in [("/dialogs/open", "open"), ("/dialogs/save", "save")] {
        app.post(path)
            .follow_redirects()
            .await
            .assert_ok()
            .assert_dont_see("secret-token")
            .assert_dont_see("internal open failure")
            .assert_dont_see("internal save failure")
            .assert_inertia()
            .component("Dialogs/Index")
            .flash("dialogResult.action", action)
            .flash("dialogResult.outcome", "failed")
            .flash("dialogResult.message", FAILURE_MESSAGE)
            .missing_flash("dialogResult.paths");
    }
}

#[cfg(unix)]
#[tokio::test]
async fn non_utf8_selected_paths_are_reported_as_failed() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;

    let invalid = PathBuf::from(OsString::from_vec(vec![b'/', b't', b'm', b'p', b'/', 0xff]));
    let fake = TauriFake::new();
    fake.script_open_files(Some(vec![invalid.clone()]));
    fake.script_save_file(Some(invalid));

    let app = app_with_fake(&fake);

    for (path, action) in [("/dialogs/open", "open"), ("/dialogs/save", "save")] {
        app.post(path)
            .follow_redirects()
            .await
            .assert_ok()
            .assert_inertia()
            .flash("dialogResult.action", action)
            .flash("dialogResult.outcome", "failed")
            .flash("dialogResult.message", FAILURE_MESSAGE)
            .missing_flash("dialogResult.paths");
    }
}

#[tokio::test]
async fn detached_desktop_handle_reports_failure_without_leaking_details() {
    let app = app::testing::create();

    app.post("/dialogs/open")
        .follow_redirects()
        .await
        .assert_ok()
        .assert_dont_see("requires the application to be running inside Tauri")
        .assert_inertia()
        .flash("dialogResult.action", "open")
        .flash("dialogResult.outcome", "failed")
        .flash("dialogResult.message", FAILURE_MESSAGE);
}
