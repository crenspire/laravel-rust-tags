//! The package's table names, shared with the Go package so both can use one database.

/// The `tags` table.
pub(crate) const TAGS: &str = "tags";
/// The polymorphic join table between tags and the models they're attached to.
pub(crate) const TAGGABLES: &str = "taggables";
