//! The `HasTags` trait, which gives any model tags.

use std::future::Future;

use laravel::db::col;
use laravel::model::Model;

use crate::names::{IntoNames, clean};
use crate::support::{atomically, ids_named, taggable};
use crate::tag::{Tag, find_or_create_many};

/// Tags for any model.
///
/// The trait is implemented for every [`Model`], so importing it is all a model needs. Links are
/// keyed by the model's morph name and key, so a post's tags never show up under the video with
/// the same key:
///
/// ```no_run
/// use crenspire_tags::HasTags;
/// # use laravel::model::model;
/// # #[model] pub struct Post { pub id: i64 }
///
/// # async fn example(post: Post) -> laravel::Result<()> {
/// post.attach_tags(["go", "laravel"]).await?;
/// post.attach_tags_of_type("color", ["red"]).await?;
///
/// let names = post.tag_names().await?;
/// # Ok(()) }
/// ```
///
/// Every method queries the database. `kind` names a tag type, such as `color`; the methods
/// without `_of_type` work on plain tags, whose type is NULL.
pub trait HasTags: Model {
    /// Attaches the plain tags named `names`, creating the ones that don't exist. Tags the model
    /// already has stay as they are.
    ///
    /// # Errors
    ///
    /// Fails when a query fails.
    fn attach_tags(&self, names: impl IntoNames) -> impl Future<Output = laravel::Result<()>> + Send {
        attach(self, names.into_names(), None)
    }

    /// Attaches the tags named `names` of type `kind`, creating the ones that don't exist.
    ///
    /// # Errors
    ///
    /// Fails when a query fails.
    fn attach_tags_of_type(
        &self,
        kind: &str,
        names: impl IntoNames,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        attach(self, names.into_names(), Some(kind.to_owned()))
    }

    /// Attaches tags you already have.
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    fn attach_tag_models(&self, tags: &[Tag]) -> impl Future<Output = laravel::Result<()>> + Send {
        let ids: Vec<i64> = tags.iter().map(|tag| tag.id).collect();
        let link = taggable(self);

        async move { link.attach(&ids).await }
    }

    /// Detaches the plain tags named `names`. The tags themselves stay.
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    fn detach_tags(&self, names: impl IntoNames) -> impl Future<Output = laravel::Result<()>> + Send {
        detach(self, names.into_names(), None)
    }

    /// Detaches the tags named `names` of type `kind`.
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    fn detach_tags_of_type(
        &self,
        kind: &str,
        names: impl IntoNames,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        detach(self, names.into_names(), Some(kind.to_owned()))
    }

    /// Detaches every tag. The `taggables` table can't hold a foreign key to every model type, so
    /// call it when you delete a tagged model, for example from its `deleting` hook.
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    fn detach_all_tags(&self) -> impl Future<Output = laravel::Result<()>> + Send {
        let link = taggable(self);

        async move {
            link.links().delete().await?;
            Ok(())
        }
    }

    /// Makes the plain tags named `names` the model's only tags, of any type. No names detach
    /// every tag.
    ///
    /// # Errors
    ///
    /// Fails when a query fails; nothing changes then.
    fn sync_tags(&self, names: impl IntoNames) -> impl Future<Output = laravel::Result<()>> + Send {
        sync(self, names.into_names(), None, false)
    }

    /// Makes the tags named `names` the model's only tags of type `kind`. Tags of other types stay.
    ///
    /// # Errors
    ///
    /// Fails when a query fails; nothing changes then.
    fn sync_tags_of_type(&self, kind: &str, names: impl IntoNames) -> impl Future<Output = laravel::Result<()>> + Send {
        sync(self, names.into_names(), Some(kind.to_owned()), true)
    }

    /// Returns the model's tags of every type, in order.
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    fn tags(&self) -> impl Future<Output = laravel::Result<Vec<Tag>>> + Send {
        let link = taggable(self);

        async move {
            Tag::query()
                .filter(Tag::id.is_in(link.links().select(["tag_id"])))
                .scope(Tag::ordered)
                .get()
                .await
        }
    }

    /// Returns the model's tags of type `kind` (`None` for plain tags), in order.
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    fn tags_of_type(&self, kind: Option<&str>) -> impl Future<Output = laravel::Result<Vec<Tag>>> + Send {
        let link = taggable(self);
        let kind = kind.map(str::to_owned);

        async move {
            Tag::query()
                .filter(Tag::id.is_in(link.links().select(["tag_id"])))
                .filter(Tag::of_type(kind.as_deref()))
                .scope(Tag::ordered)
                .get()
                .await
        }
    }

    /// Returns the names of the model's plain tags, in order.
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    fn tag_names(&self) -> impl Future<Output = laravel::Result<Vec<String>>> + Send {
        let tags = self.tags_of_type(None);

        async move { Ok(tags.await?.into_iter().map(|tag| tag.name).collect()) }
    }

    /// Returns the names of the model's tags of type `kind`, in order.
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    fn tag_names_of_type(&self, kind: &str) -> impl Future<Output = laravel::Result<Vec<String>>> + Send {
        let tags = self.tags_of_type(Some(kind));

        async move { Ok(tags.await?.into_iter().map(|tag| tag.name).collect()) }
    }

    /// Returns whether the model has the plain tag named `name`.
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    fn has_tag(&self, name: &str) -> impl Future<Output = laravel::Result<bool>> + Send {
        has(self, name.to_owned(), None)
    }

    /// Returns whether the model has the tag named `name` of type `kind`.
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    fn has_tag_of_type(&self, kind: &str, name: &str) -> impl Future<Output = laravel::Result<bool>> + Send {
        has(self, name.to_owned(), Some(kind.to_owned()))
    }
}

impl<M: Model> HasTags for M {}

async fn attach<M: Model>(model: &M, names: Vec<String>, kind: Option<String>) -> laravel::Result<()> {
    let link = taggable(model);

    atomically(Box::pin(async move {
        let tags = find_or_create_many(names, kind.as_deref()).await?;
        let ids: Vec<i64> = tags.iter().map(|tag| tag.id).collect();
        link.attach(&ids).await
    }))
    .await
}

async fn detach<M: Model>(model: &M, names: Vec<String>, kind: Option<String>) -> laravel::Result<()> {
    let names = clean(names);
    taggable(model)
        .links()
        .filter(col("tag_id").is_in(ids_named(&names, kind.as_deref())))
        .delete()
        .await?;

    Ok(())
}

async fn sync<M: Model>(model: &M, names: Vec<String>, kind: Option<String>, only_kind: bool) -> laravel::Result<()> {
    let link = taggable(model);

    atomically(Box::pin(async move {
        let tags = find_or_create_many(names, kind.as_deref()).await?;
        let ids: Vec<i64> = tags.iter().map(|tag| tag.id).collect();

        let mut stale = link.links();
        if only_kind {
            stale = stale.filter(
                col("tag_id").is_in(
                    laravel::db::table(crate::tables::TAGS)
                        .select(["id"])
                        .filter(col("type").eq(kind.clone())),
                ),
            );
        }
        if !ids.is_empty() {
            stale = stale.filter(col("tag_id").is_not_in(ids.clone()));
        }
        stale.delete().await?;

        link.attach(&ids).await
    }))
    .await
}

async fn has<M: Model>(model: &M, name: String, kind: Option<String>) -> laravel::Result<bool> {
    taggable(model)
        .links()
        .filter(col("tag_id").is_in(ids_named(&[name], kind.as_deref())))
        .exists()
        .await
}
