use laravel::db::Transaction;

use crate::{KeyType, TagsConfig};

/// Creates the `tags` and `taggables` tables. The name and the tables match the Go package's
/// migration, so both stacks can share one database.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    let key_type = laravel::config().section::<TagsConfig>().key_type;

    tx.schema()
        .create("tags", |table| {
            table.id();
            table.string("name");
            table.string("slug");
            table.string("type").nullable();
            table.big_integer("order_column").default(0);
            table.timestamps();
            table.unique(["name", "type"]);
            table.index("slug");
            table.index(["type", "order_column"]);
        })
        .await?;

    tx.schema()
        .create("taggables", |table| {
            table.foreign_id("tag_id").constrained().cascade_on_delete();
            table.string("taggable_type");
            match key_type {
                KeyType::Int => table.big_integer("taggable_id"),
                KeyType::Uuid => table.uuid("taggable_id"),
                KeyType::String => table.string("taggable_id"),
            };
            table.unique(["tag_id", "taggable_type", "taggable_id"]);
            table.index(["taggable_id", "taggable_type"]);
        })
        .await
}
