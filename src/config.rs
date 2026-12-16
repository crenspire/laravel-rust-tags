//! The package's settings, read from `TAGS_*` environment variables.

use std::fmt;
use std::str::FromStr;

use laravel::config::Section;

/// The column type that stores your models' keys in the `taggable_id` column of the `taggables`
/// table.
///
/// Pick the one that matches the primary key of the models you tag. `TAGS_KEY_TYPE` sets it to
/// `int`, `uuid`, or `string`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum KeyType {
    /// A big integer column, for `i64`, `u64`, and the other integer keys.
    #[default]
    Int,
    /// A UUID column, for `Uuid` keys.
    Uuid,
    /// A string column, for `Ulid` and `String` keys.
    String,
}

impl KeyType {
    /// Returns the name that `TAGS_KEY_TYPE` uses for this key type.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Int => "int",
            Self::Uuid => "uuid",
            Self::String => "string",
        }
    }
}

impl fmt::Display for KeyType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for KeyType {
    type Err = InvalidKeyType;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "int" => Ok(Self::Int),
            "uuid" => Ok(Self::Uuid),
            "string" => Ok(Self::String),
            _ => Err(InvalidKeyType(value.to_owned())),
        }
    }
}

/// The error for a `TAGS_KEY_TYPE` that isn't `int`, `uuid`, or `string`.
///
/// The application doesn't start with such a value, and its startup error names the variable.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` isn't a key type: use `int`, `uuid`, or `string`, the type of your models' keys")]
pub struct InvalidKeyType(pub String);

/// The package's configuration section.
///
/// An application may change the settings in code from `with_config`, which runs after the
/// package's provider:
///
/// ```no_run
/// use crenspire_tags::{KeyType, TagsConfig};
/// use laravel::Application;
///
/// Application::configure().with_config(|config, _| {
///     config.section_mut::<TagsConfig>().key_type = KeyType::Uuid;
/// });
/// ```
#[derive(Debug, Clone, Section)]
pub struct TagsConfig {
    /// The column type of `taggables.taggable_id`. Changing it after the migrations have run needs
    /// a migration of your own.
    #[env("TAGS_KEY_TYPE", default = KeyType::Int)]
    pub key_type: KeyType,
}
