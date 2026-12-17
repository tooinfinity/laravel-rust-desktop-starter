use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("notes", |table| {
            table.uuid("id").primary();
            table.string("title");
            table.text("content").nullable();
            table.timestamps();
        })
        .await
}
