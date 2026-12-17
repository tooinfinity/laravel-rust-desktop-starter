use app::models::Note;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn notes_index_lists_existing_notes(app: Application) -> laravel::Result<()> {
    create!(Note {
        title: "First note",
        content: Some("Remember this".to_owned()),
    })
    .await?;
    create!(Note {
        title: "Second note",
        content: None::<String>,
    })
    .await?;

    app.get("/notes")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Notes/Index")
        .satisfies("notes", |notes: Vec<serde_json::Value>| {
            notes.len() == 2
                && notes
                    .iter()
                    .any(|note| note["title"] == "First note" && note["content"] == "Remember this")
                && notes
                    .iter()
                    .any(|note| note["title"] == "Second note" && note["content"].is_null())
        });

    Ok(())
}

#[laravel::test]
async fn users_can_create_a_note(app: Application) -> laravel::Result<()> {
    app.post("/notes")
        .form([("title", "Buy milk"), ("content", "Two litres")])
        .await
        .assert_redirect_to("/notes");

    let note = Note::query().first().await?.expect("the note should be stored");
    assert_eq!(note.title, "Buy milk");
    assert_eq!(note.content.as_deref(), Some("Two litres"));

    Ok(())
}

#[laravel::test]
async fn notes_require_a_title(app: Application) -> laravel::Result<()> {
    app.post("/notes")
        .from("/notes")
        .form([("title", "   "), ("content", "Still here")])
        .await
        .assert_redirect_back_with_errors(&["title"]);

    assert!(Note::query().first().await?.is_none());

    Ok(())
}

#[laravel::test]
async fn edit_page_shows_the_note(app: Application) -> laravel::Result<()> {
    let note = create!(Note {
        title: "Draft",
        content: Some("Draft body".to_owned()),
    })
    .await?;

    app.get(format!("/notes/{}/edit", note.id))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Notes/Edit")
        .equals("note.title", "Draft")
        .equals("note.content", "Draft body");

    Ok(())
}

#[laravel::test]
async fn users_can_update_and_clear_a_note(app: Application) -> laravel::Result<()> {
    let note = create!(Note {
        title: "Draft",
        content: Some("Draft body".to_owned()),
    })
    .await?;
    let url = format!("/notes/{}", note.id);

    app.put(&url)
        .form([("title", "Published"), ("content", "Updated body")])
        .await
        .assert_redirect_to("/notes");

    let updated = Note::query().first().await?.expect("the note should still exist");
    assert_eq!(updated.title, "Published");
    assert_eq!(updated.content.as_deref(), Some("Updated body"));

    app.put(&url)
        .form([("title", "Published"), ("content", "")])
        .await
        .assert_redirect_to("/notes");

    let cleared = Note::query().first().await?.expect("the note should still exist");
    assert_eq!(cleared.title, "Published");
    assert_eq!(cleared.content, None);

    Ok(())
}

#[laravel::test]
async fn users_can_delete_a_note(app: Application) -> laravel::Result<()> {
    let note = create!(Note {
        title: "Temporary",
        content: None::<String>,
    })
    .await?;

    app.delete(format!("/notes/{}", note.id))
        .await
        .assert_redirect_to("/notes");

    assert!(Note::query().first().await?.is_none());

    Ok(())
}
