//! The test application: tagged `Post` and `Video` models and their tables.

#![allow(dead_code, reason = "each test crate uses a part of the helpers")]

use crenspire_tags::TagsServiceProvider;
use laravel::foundation::ApplicationBuilder;
use laravel::model::model;
use laravel::testing::prelude::*;

laravel::db::migrations!(pub fn migrations = "tests/migrations");

/// A tagged post.
#[model]
pub struct Post {
    pub id: i64,
    pub title: String,
}

/// Another tagged model, to check that one model type's tags never leak into another's.
#[model]
pub struct Video {
    pub id: i64,
    pub title: String,
}

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("DB_CONNECTION", "sqlite"), ("DATABASE_URL", "sqlite::memory:")])
        .with_providers(|providers| {
            providers.add(TagsServiceProvider);
        })
        .with_migrations(migrations())
        .refresh_database()
}

pub fn create() -> Application {
    configure().create()
}

/// Returns the keys of `models`, sorted.
pub fn keys(models: &[Post]) -> Vec<i64> {
    let mut keys: Vec<i64> = models.iter().map(|post| post.id).collect();
    keys.sort_unstable();
    keys
}
