//! Tags for any [Laravel Rust](https://github.com/laravel/rust-framework) model, in the spirit of
//! `spatie/laravel-tags`.
//!
//! Tags live in one `tags` table and are attached to models through the polymorphic `taggables`
//! table, so posts, videos, and products can share them. A tag may have a type, such as `color`.
//! Register the provider in `src/app.rs`:
//!
//! ```no_run
//! use laravel::Application;
//!
//! Application::configure().with_providers(|providers| {
//!     providers.add(crenspire_tags::TagsServiceProvider);
//! });
//! ```
//!
//! Then tag any model through [`HasTags`] and find models with the query [`scopes`]:
//!
//! ```no_run
//! use crenspire_tags::{HasTags, with_any_tags};
//! # use laravel::model::model;
//! # #[model] pub struct Post { pub id: i64 }
//!
//! # async fn example(post: Post) -> laravel::Result<()> {
//! post.attach_tags(["go", "laravel"]).await?;
//! post.attach_tags_of_type("color", "red").await?;
//!
//! let tagged = Post::query().scope(with_any_tags("go")).get().await?;
//! # Ok(()) }
//! ```
//!
//! # Configuration
//!
//! [`TagsConfig`] reads one environment variable:
//!
//! | Variable | Default | Meaning |
//! | --- | --- | --- |
//! | `TAGS_KEY_TYPE` | `int` | Column type of `taggables.taggable_id`: `int`, `uuid`, or `string`. Set it before the first `migrate`. |
//!
//! The package targets Laravel Rust 0.3, which is in beta, and may need changes when the framework
//! releases breaking changes.

#![warn(missing_docs)]

mod config;
mod has_tags;
mod names;
pub mod scopes;
mod support;
mod tables;
mod tag;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

pub use self::config::{InvalidKeyType, KeyType, TagsConfig};
pub use self::has_tags::HasTags;
pub use self::names::IntoNames;
pub use self::scopes::{
    with_all_tags, with_all_tags_of_type, with_any_tags, with_any_tags_of_type, with_tags_of_type, without_tags,
    without_tags_of_type,
};
pub use self::tag::{
    Tag, all_tags, delete_tags, find_or_create, find_or_create_many, find_tag, find_tag_by_slug, set_order, swap_order,
    tags_of_type, types,
};

laravel::db::migrations!(fn migrations = "database/migrations");

/// The package's service provider. Register it in `src/app.rs` with `with_providers`.
///
/// It reads [`TagsConfig`] from the environment and adds the migration that creates the `tags`
/// and `taggables` tables.
#[derive(Debug, Clone, Copy, Default)]
pub struct TagsServiceProvider;

impl ServiceProvider for TagsServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
    }
}
