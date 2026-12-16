//! The `Tag` model and the functions that find, create, list, and order tags.

use laravel::db::{self, Builder, Condition, col};
use laravel::model::{Draft, Hooks, model};
use laravel::str::Str;
use laravel::time::Timestamp;

use crate::names::{IntoNames, clean};
use crate::support::atomically;

/// A named tag, optionally of a type such as `color`, stored in the `tags` table.
///
/// `Tag` is an ordinary model, so you may query it yourself:
///
/// ```no_run
/// use crenspire_tags::Tag;
///
/// # async fn example() -> laravel::Result<()> {
/// let colors = Tag::query().filter(Tag::of_type(Some("color"))).scope(Tag::ordered).get().await?;
/// # Ok(()) }
/// ```
#[model(hooks)]
pub struct Tag {
    /// The tag's key.
    pub id: i64,
    /// The tag as people write it, such as `Laravel Rust`.
    pub name: String,
    /// The name as a URL slug, such as `laravel-rust`.
    pub slug: String,
    /// The tag's type, such as `color`, or `None` for a plain tag.
    #[column("type")]
    #[serde(rename = "type")]
    pub kind: Option<String>,
    /// Sorts tags within their type; a new tag goes last.
    pub order_column: i64,
    /// When the tag was created.
    pub created_at: Timestamp,
    /// When the tag last changed.
    pub updated_at: Timestamp,
}

impl Hooks for Tag {
    /// Fills a new tag's slug from its name, and puts it after the other tags of its type.
    async fn creating(draft: &mut Draft<Self>) -> laravel::Result<()> {
        let name = draft.get(Tag::name).cloned().unwrap_or_default();
        if draft.get(Tag::slug).is_none_or(String::is_empty) {
            draft.set(Tag::slug, name.slug());
        }
        if draft.get(Tag::order_column).is_none_or(|order| *order == 0) {
            let kind = draft.get(Tag::kind).cloned().flatten();
            let last = db::table(crate::tables::TAGS)
                .filter(col("type").eq(kind))
                .max::<i64>("order_column")
                .await?;
            draft.set(Tag::order_column, last.unwrap_or(0) + 1);
        }

        Ok(())
    }
}

impl Tag {
    /// Matches the tags of type `kind`, or the plain tags for `None`.
    pub fn of_type(kind: Option<&str>) -> Condition {
        Tag::kind.eq(kind.map(str::to_owned))
    }

    /// Matches the tags whose name contains `text`, for autocompletion.
    pub fn containing(text: &str) -> Condition {
        Tag::name.contains(text)
    }

    /// Sorts tags by type, then by their order.
    pub fn ordered(query: Builder<Tag>) -> Builder<Tag> {
        query
            .order_by(Tag::kind.asc())
            .order_by(Tag::order_column.asc())
            .order_by(Tag::id.asc())
    }
}

/// Returns the tag named `name` of type `kind` (`None` for a plain tag), creating it when it
/// doesn't exist.
///
/// # Errors
///
/// Fails when a query fails.
pub async fn find_or_create(name: &str, kind: Option<&str>) -> laravel::Result<Tag> {
    let kind = kind.map(str::to_owned);
    Tag::first_or_create(
        Tag::name.eq(name) & Tag::kind.eq(kind.clone()),
        Tag::create().name(name.to_owned()).kind(kind),
    )
    .await
}

/// Returns the tags named `names` of type `kind`, in the order of `names`, creating the ones that
/// don't exist. Blank and repeated names are skipped.
///
/// # Errors
///
/// Fails when a query fails.
pub async fn find_or_create_many(names: impl IntoNames, kind: Option<&str>) -> laravel::Result<Vec<Tag>> {
    let mut tags = Vec::new();
    for name in clean(names.into_names()) {
        tags.push(find_or_create(&name, kind).await?);
    }

    Ok(tags)
}

/// Returns the tag named `name` of type `kind`, or `None`.
///
/// # Errors
///
/// Fails when the query fails.
pub async fn find_tag(name: &str, kind: Option<&str>) -> laravel::Result<Option<Tag>> {
    Tag::first_where(Tag::name.eq(name) & Tag::of_type(kind)).await
}

/// Returns the tag whose slug is `slug` of type `kind`, or `None`.
///
/// # Errors
///
/// Fails when the query fails.
pub async fn find_tag_by_slug(slug: &str, kind: Option<&str>) -> laravel::Result<Option<Tag>> {
    Tag::query()
        .filter(Tag::slug.eq(slug) & Tag::of_type(kind))
        .scope(Tag::ordered)
        .first()
        .await
}

/// Returns every tag, of every type, in order.
///
/// # Errors
///
/// Fails when the query fails.
pub async fn all_tags() -> laravel::Result<Vec<Tag>> {
    Tag::query().scope(Tag::ordered).get().await
}

/// Returns the tags of type `kind` (`None` for plain tags), in order.
///
/// # Errors
///
/// Fails when the query fails.
pub async fn tags_of_type(kind: Option<&str>) -> laravel::Result<Vec<Tag>> {
    Tag::query().filter(Tag::of_type(kind)).scope(Tag::ordered).get().await
}

/// Returns the distinct types that tags have, sorted, leaving out plain tags.
///
/// # Errors
///
/// Fails when the query fails.
pub async fn types() -> laravel::Result<Vec<String>> {
    db::table(crate::tables::TAGS)
        .select(["type"])
        .distinct()
        .filter(col("type").is_not_null())
        .order_by(col("type").asc())
        .pluck::<String>("type")
        .await
}

/// Deletes the tags named `names` of type `kind`, which detaches them from every model, and
/// returns how many it deleted.
///
/// # Errors
///
/// Fails when the query fails.
pub async fn delete_tags(names: impl IntoNames, kind: Option<&str>) -> laravel::Result<u64> {
    db::table(crate::tables::TAGS)
        .filter(col("name").is_in(clean(names.into_names())))
        .filter(col("type").eq(kind.map(str::to_owned)))
        .delete()
        .await
}

/// Makes `ids` the order of their tags: the first gets `order_column` 1, the second 2, and so on.
///
/// # Errors
///
/// Fails when a query fails; no order changes then.
pub async fn set_order(ids: impl IntoIterator<Item = i64>) -> laravel::Result<()> {
    let ids: Vec<i64> = ids.into_iter().collect();

    atomically(Box::pin(async move {
        for (position, id) in (1_i64..).zip(ids) {
            db::table(crate::tables::TAGS)
                .filter(col("id").eq(id))
                .update(db::Values::new().set("order_column", position))
                .await?;
        }

        Ok(())
    }))
    .await
}

/// Exchanges the order of two tags.
///
/// # Errors
///
/// Fails when a query fails; no order changes then.
pub async fn swap_order(first: &Tag, second: &Tag) -> laravel::Result<()> {
    set_orders(vec![(first.id, second.order_column), (second.id, first.order_column)]).await
}

async fn set_orders(orders: Vec<(i64, i64)>) -> laravel::Result<()> {
    atomically(Box::pin(async move {
        for (id, order) in orders {
            db::table(crate::tables::TAGS)
                .filter(col("id").eq(id))
                .update(db::Values::new().set("order_column", order))
                .await?;
        }

        Ok(())
    }))
    .await
}
