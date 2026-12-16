//! Helpers shared by the package's modules.

use std::future::Future;
use std::pin::Pin;

use laravel::db::{self, Builder, Values, col};
use laravel::model::Model;

use crate::tables::TAGGABLES;

/// Work to run in a transaction.
pub(crate) type Work<'a> = Pin<Box<dyn Future<Output = laravel::Result<()>> + Send + 'a>>;

/// Runs `work` in a transaction on the default connection. Boxing the work keeps this function
/// free of the callers' model types.
pub(crate) async fn atomically(work: Work<'_>) -> laravel::Result<()> {
    db::transaction(async move |_| work.await).await
}

/// The polymorphic reference to a tagged model: its morph name and key.
#[derive(Debug, Clone)]
pub(crate) struct Taggable<K> {
    pub(crate) morph: &'static str,
    pub(crate) key: K,
}

/// Returns the reference to `model`.
pub(crate) fn taggable<M: Model>(model: &M) -> Taggable<M::Key> {
    Taggable {
        morph: M::META.morph,
        key: M::META.key.get(model).clone(),
    }
}

impl<K: laravel::model::ModelKey> Taggable<K> {
    /// Returns a query of the model's rows in the `taggables` table.
    pub(crate) fn links(&self) -> Builder {
        db::table(TAGGABLES)
            .filter(col("taggable_type").eq(self.morph))
            .filter(col("taggable_id").eq(self.key.clone()))
    }

    /// Links the model to each of `ids`, keeping links that already exist.
    pub(crate) async fn attach(&self, ids: &[i64]) -> laravel::Result<()> {
        if ids.is_empty() {
            return Ok(());
        }

        let rows: Vec<Values> = ids
            .iter()
            .map(|id| {
                Values::new()
                    .set("tag_id", *id)
                    .set("taggable_type", self.morph)
                    .set("taggable_id", self.key.clone())
            })
            .collect();
        db::table(TAGGABLES).insert_or_ignore(rows).await?;

        Ok(())
    }
}

/// Selects the `id` of each tag of type `kind` named one of `names`.
pub(crate) fn ids_named(names: &[String], kind: Option<&str>) -> Builder {
    db::table(crate::tables::TAGS)
        .select(["id"])
        .filter(col("name").is_in(names))
        .filter(col("type").eq(kind.map(str::to_owned)))
}
