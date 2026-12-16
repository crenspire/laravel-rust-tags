//! Query scopes that find models by their tags.
//!
//! Each function returns a scope for a model query's `scope` method:
//!
//! ```no_run
//! use crenspire_tags::{with_all_tags, with_any_tags, without_tags};
//! # use laravel::model::model;
//! # #[model] pub struct Post { pub id: i64 }
//!
//! # async fn example() -> laravel::Result<()> {
//! let posts = Post::query().scope(with_any_tags(["go", "rust"])).get().await?;
//! let both = Post::query().scope(with_all_tags(["go", "rust"])).get().await?;
//! let others = Post::query().scope(without_tags("draft")).get().await?;
//! # Ok(()) }
//! ```
//!
//! The scopes compare the model's key with `taggables.taggable_id`.

use laravel::db::{self, Builder, col};
use laravel::model::Model;

use crate::names::{IntoNames, clean};
use crate::tables::{TAGGABLES, TAGS};

/// A scope that keeps the models with at least one of the plain tags named `names`.
pub fn with_any_tags<M: Model>(names: impl IntoNames) -> impl FnOnce(Builder<M>) -> Builder<M> {
    any_of(names.into_names(), None)
}

/// A scope that keeps the models with at least one of the tags named `names` of type `kind`.
pub fn with_any_tags_of_type<M: Model>(kind: &str, names: impl IntoNames) -> impl FnOnce(Builder<M>) -> Builder<M> {
    any_of(names.into_names(), Some(kind.to_owned()))
}

/// A scope that keeps the models with every one of the plain tags named `names`. No names keep
/// every model.
pub fn with_all_tags<M: Model>(names: impl IntoNames) -> impl FnOnce(Builder<M>) -> Builder<M> {
    all_of(names.into_names(), None)
}

/// A scope that keeps the models with every one of the tags named `names` of type `kind`.
pub fn with_all_tags_of_type<M: Model>(kind: &str, names: impl IntoNames) -> impl FnOnce(Builder<M>) -> Builder<M> {
    all_of(names.into_names(), Some(kind.to_owned()))
}

/// A scope that keeps the models with none of the plain tags named `names`.
pub fn without_tags<M: Model>(names: impl IntoNames) -> impl FnOnce(Builder<M>) -> Builder<M> {
    none_of(names.into_names(), None)
}

/// A scope that keeps the models with none of the tags named `names` of type `kind`.
pub fn without_tags_of_type<M: Model>(kind: &str, names: impl IntoNames) -> impl FnOnce(Builder<M>) -> Builder<M> {
    none_of(names.into_names(), Some(kind.to_owned()))
}

/// A scope that keeps the models with at least one tag of any of `kinds`, whatever its name.
pub fn with_tags_of_type<M: Model>(kinds: impl IntoNames) -> impl FnOnce(Builder<M>) -> Builder<M> {
    let kinds = kinds.into_names();

    move |query| {
        let links = db::table(TAGGABLES)
            .select(["taggable_id"])
            .filter(col("taggable_type").eq(M::META.morph))
            .filter(col("tag_id").is_in(db::table(TAGS).select(["id"]).filter(col("type").is_in(kinds))));

        query.filter(M::META.key.is_in(links))
    }
}

fn any_of<M: Model>(names: Vec<String>, kind: Option<String>) -> impl FnOnce(Builder<M>) -> Builder<M> {
    move |query| query.filter(M::META.key.is_in(tagged::<M>(&clean(names), kind.as_deref())))
}

fn all_of<M: Model>(names: Vec<String>, kind: Option<String>) -> impl FnOnce(Builder<M>) -> Builder<M> {
    move |query| {
        clean(names).into_iter().fold(query, |query, name| {
            query.filter(M::META.key.is_in(tagged::<M>(&[name], kind.as_deref())))
        })
    }
}

fn none_of<M: Model>(names: Vec<String>, kind: Option<String>) -> impl FnOnce(Builder<M>) -> Builder<M> {
    move |query| query.filter(M::META.key.is_not_in(tagged::<M>(&clean(names), kind.as_deref())))
}

/// Selects the key of each model of type `M` that has a tag of type `kind` named one of `names`.
fn tagged<M: Model>(names: &[String], kind: Option<&str>) -> Builder {
    db::table(TAGGABLES)
        .join(TAGS, col("tags.id").eq(col("taggables.tag_id")))
        .filter(col("taggables.taggable_type").eq(M::META.morph))
        .filter(col("tags.type").eq(kind.map(str::to_owned)))
        .filter(col("tags.name").is_in(names))
        .select(["taggables.taggable_id"])
}
