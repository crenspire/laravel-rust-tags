use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for name in ["posts", "videos"] {
        tx.schema()
            .create(name, |table| {
                table.id();
                table.string("title");
            })
            .await?;
    }

    Ok(())
}
