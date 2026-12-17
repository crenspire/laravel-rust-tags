# crenspire-tags

<!-- crenspire:header -->
![Laravel Rust 0.4](https://img.shields.io/badge/Laravel%20Rust-0.4-ff2d20) ![Rust 1.99+](https://img.shields.io/badge/rust-1.99%2B-dea584) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Also available for Laravel Go: [crenspire/laravel-go-tags](https://github.com/crenspire/laravel-go-tags).

<!-- crenspire:docs -->
**Documentation:** [crenspire.github.io/laravel-rust-tags](https://crenspire.github.io/laravel-rust-tags/)

Tags for any [Laravel Rust](https://github.com/laravel/rust-framework) model, in the spirit of `spatie/laravel-tags`. It's the Rust counterpart of the Go package `github.com/crenspire/laravel-go-tags`: same tables, same migration name, same environment variable, so both stacks can share a database.

> [!NOTE]
> Laravel Rust is in beta (0.x). This crate targets `laravel-rust` 0.4 and may need changes when the framework releases breaking changes.

## Installation

```shell
cargo add crenspire-tags
```

Until the crate is published on crates.io, add it from GitHub instead:

```shell
cargo add crenspire-tags --git https://github.com/crenspire/laravel-rust-tags
```

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(crenspire_tags::TagsServiceProvider);
    })
```

Run `migrate`. The crate adds two tables:

- `tags`: `id`, `name`, `slug`, `type` (nullable), `order_column`, timestamps; unique on `name` and `type`.
- `taggables`: `tag_id` (cascades on delete), `taggable_type`, `taggable_id`.

## Configuration

| Variable | Default | Meaning |
| --- | --- | --- |
| `TAGS_KEY_TYPE` | `int` | Column type of `taggables.taggable_id`: `int`, `uuid`, or `string`. Set it before the first `migrate`. |

An unknown value stops the application at startup.

## Tagging models

`HasTags` is implemented for every model, so importing it is all you need:

```rust
use crenspire_tags::HasTags;

post.attach_tags(["go", "laravel"]).await?;      // creates missing tags
post.detach_tags("laravel").await?;
post.sync_tags(input.tags).await?;               // the only tags, of any type
post.attach_tag_models(&[tag]).await?;
post.detach_all_tags().await?;                   // call from the model's `deleting` hook

product.attach_tags_of_type("color", ["red", "blue"]).await?;
product.detach_tags_of_type("color", "blue").await?;
product.sync_tags_of_type("color", input.colors).await?;  // other types stay

let tags = post.tags().await?;                    // Vec<Tag>, every type, in order
let colors = product.tags_of_type(Some("color")).await?;
let names = post.tag_names().await?;              // plain tags
let names = product.tag_names_of_type("color").await?;
let has = post.has_tag("go").await?;
let has = product.has_tag_of_type("color", "red").await?;
```

Methods without `_of_type` work on plain tags, whose type is NULL. Names may be a `&str`, a `String`, an array, a slice, or a `Vec`; blanks and repeats are skipped. Links are keyed by the model's morph name and key, so a post's tags never show up under the video with the same key.

## Query scopes

```rust
use crenspire_tags::{with_all_tags, with_any_tags, with_any_tags_of_type, with_tags_of_type, without_tags};

let posts = Post::query().scope(with_any_tags(["go", "rust"])).get().await?;
let posts = Post::query().scope(with_all_tags(["go", "rust"])).get().await?;
let posts = Post::query().scope(without_tags("draft")).get().await?;
let red = Product::query().scope(with_any_tags_of_type("color", "red")).get().await?;
let colored = Product::query().scope(with_tags_of_type("color")).get().await?;
```

`with_all_tags_of_type` and `without_tags_of_type` work the same way.

## Working with tags

```rust
let tag = crenspire_tags::find_or_create("red", Some("color")).await?;
let sizes = crenspire_tags::find_or_create_many(["s", "m", "l"], Some("size")).await?;
let tag = crenspire_tags::find_tag("red", Some("color")).await?;       // Option<Tag>
let tag = crenspire_tags::find_tag_by_slug("laravel-rust", None).await?;
let all = crenspire_tags::all_tags().await?;
let sizes = crenspire_tags::tags_of_type(Some("size")).await?;
let kinds = crenspire_tags::types().await?;
crenspire_tags::delete_tags("obsolete", None).await?;

let matches = Tag::query().filter(Tag::containing(&q)).scope(Tag::ordered).limit(10).get().await?;
```

A new tag gets its slug from its name and goes last among the tags of its type. Reorder with `set_order([id3, id1, id2])` or `swap_order(&a, &b)`. The type column is the `kind` field in Rust (`type` is a keyword); it still serializes as `"type"`.

## Eager loading

The framework's `#[morph_to_many]` needs a `#[morph]` enum of your own models and a `#[join_row(table = "taggables")]`, which only your application can declare. Declare them as the [relationships guide](https://github.com/laravel/rust-framework/blob/0.x/docs/model-relationships.md#many-to-many-polymorphic-relationships) shows, with `crenspire_tags::Tag` as the related model, to load tags with `with(Post::tags)`.

## Testing

```shell
cargo test
```

The tests use an in-memory SQLite database.

## Roadmap

- Translatable tag names with `crenspire-translatable`
- A `tags:clean` command for unused tags
- Usage counts per tag

## More packages

This package is one of crenspire's community packages for Laravel Rust. See them all at [github.com/crenspire](https://github.com/crenspire).

## License

MIT
