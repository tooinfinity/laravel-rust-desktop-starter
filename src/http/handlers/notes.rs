use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::Note;

#[laravel::input(fills = Note)]
#[validate(anyone)]
pub struct NoteInput {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(10000))]
    pub content: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let notes = Note::query()
        .order_by(Note::created_at.desc())
        .order_by(Note::id.desc())
        .get()
        .await?;

    Ok(inertia::render("Notes/Index", props! { notes }))
}

pub async fn store(Valid(input): Valid<NoteInput>) -> laravel::Result<Redirect> {
    create!(Note { ..input }).await?;

    Ok(redirect!(index))
}

pub async fn edit(note: Note) -> Page {
    inertia::render("Notes/Edit", props! { note })
}

pub async fn update(mut note: Note, Valid(input): Valid<NoteInput>) -> laravel::Result<Redirect> {
    update!(note { ..input }).await?;

    Ok(redirect!(index))
}

pub async fn destroy(note: Note) -> laravel::Result<Redirect> {
    note.delete().await?;

    Ok(redirect!(index))
}
