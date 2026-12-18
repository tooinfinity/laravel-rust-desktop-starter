use std::path::PathBuf;

use laravel::container::Inject;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel_rust_tauri::Tauri;

const OPEN_TITLE: &str = "Open files";
const SAVE_TITLE: &str = "Save file";
const SAVE_FILE_NAME: &str = "notes-export.md";
const MARKDOWN_EXTENSIONS: &[&str] = &["md", "markdown"];
const TEXT_EXTENSIONS: &[&str] = &["txt"];
const FAILURE_MESSAGE: &str = "The file dialog could not be completed. Please try again.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
enum DialogAction {
    Open,
    Save,
}

impl DialogAction {
    fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Save => "save",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
enum DialogOutcome {
    Selected,
    Cancelled,
    Failed,
}

#[derive(Debug, serde::Serialize)]
struct DialogResult {
    action: DialogAction,
    outcome: DialogOutcome,
    #[serde(skip_serializing_if = "Option::is_none")]
    paths: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<&'static str>,
}

impl DialogResult {
    fn selected(action: DialogAction, paths: Vec<String>) -> Self {
        Self {
            action,
            outcome: DialogOutcome::Selected,
            paths: Some(paths),
            message: None,
        }
    }

    fn cancelled(action: DialogAction) -> Self {
        Self {
            action,
            outcome: DialogOutcome::Cancelled,
            paths: None,
            message: None,
        }
    }

    fn failed(action: DialogAction) -> Self {
        Self {
            action,
            outcome: DialogOutcome::Failed,
            paths: None,
            message: Some(FAILURE_MESSAGE),
        }
    }
}

fn utf8_paths(paths: &[PathBuf]) -> Option<Vec<String>> {
    paths.iter().map(|path| path.to_str().map(str::to_owned)).collect()
}

pub async fn index() -> Page {
    inertia::render("Dialogs/Index", props! {})
}

pub async fn open(tauri: Inject<Tauri>) -> laravel::Result<Redirect> {
    let result = match tauri
        .dialog()
        .file()
        .title(OPEN_TITLE)
        .filter("Markdown", MARKDOWN_EXTENSIONS)
        .filter("Text", TEXT_EXTENSIONS)
        .pick_files()
        .await
    {
        Ok(Some(paths)) => match utf8_paths(&paths) {
            Some(paths) => DialogResult::selected(DialogAction::Open, paths),
            None => {
                tracing::warn!("native file-open dialog returned a path that is not valid UTF-8");
                DialogResult::failed(DialogAction::Open)
            }
        },
        Ok(None) => DialogResult::cancelled(DialogAction::Open),
        Err(error) => {
            tracing::error!(%error, action = DialogAction::Open.as_str(), "native file dialog failed");
            DialogResult::failed(DialogAction::Open)
        }
    };

    inertia::flash("dialogResult", result)?;
    Ok(Redirect::to("/dialogs"))
}

pub async fn save(tauri: Inject<Tauri>) -> laravel::Result<Redirect> {
    let result = match tauri
        .dialog()
        .file()
        .title(SAVE_TITLE)
        .file_name(SAVE_FILE_NAME)
        .filter("Markdown", MARKDOWN_EXTENSIONS)
        .filter("Text", TEXT_EXTENSIONS)
        .save_file()
        .await
    {
        Ok(Some(path)) => match path.to_str() {
            Some(path) => DialogResult::selected(DialogAction::Save, vec![path.to_owned()]),
            None => {
                tracing::warn!("native save dialog returned a path that is not valid UTF-8");
                DialogResult::failed(DialogAction::Save)
            }
        },
        Ok(None) => DialogResult::cancelled(DialogAction::Save),
        Err(error) => {
            tracing::error!(%error, action = DialogAction::Save.as_str(), "native file dialog failed");
            DialogResult::failed(DialogAction::Save)
        }
    };

    inertia::flash("dialogResult", result)?;
    Ok(Redirect::to("/dialogs"))
}
