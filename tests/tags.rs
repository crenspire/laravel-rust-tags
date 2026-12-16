mod common;

use common::{Post, Video, keys};
use crenspire_tags::{
    HasTags, Tag, find_or_create_many, find_tag, set_order, swap_order, tags_of_type, types, with_all_tags,
    with_any_tags, with_any_tags_of_type, with_tags_of_type, without_tags,
};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test(app = common::create)]
async fn attaching_creates_missing_tags_in_order(_app: Application) -> laravel::Result<()> {
    let post = create!(Post { title: "Hello" }).await?;

    post.attach_tags(["go", "laravel", "go", ""]).await?;
    post.attach_tags(["laravel", "web"]).await?;

    assert_eq!(post.tag_names().await?, ["go", "laravel", "web"]);
    let laravel = find_tag("laravel", None).await?.expect("the tag should exist");
    assert_eq!(laravel.slug, "laravel");
    assert_eq!(laravel.order_column, 2);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn types_keep_tags_apart(_app: Application) -> laravel::Result<()> {
    let post = create!(Post { title: "Hello" }).await?;

    post.attach_tags("red").await?;
    post.attach_tags_of_type("color", ["red", "blue"]).await?;

    assert_eq!(post.tag_names().await?, ["red"]);
    assert_eq!(post.tag_names_of_type("color").await?, ["red", "blue"]);
    assert_eq!(types().await?, ["color"]);
    assert!(post.has_tag_of_type("color", "blue").await?);
    assert!(!post.has_tag("blue").await?);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn detaching_and_syncing(_app: Application) -> laravel::Result<()> {
    let post = create!(Post { title: "Hello" }).await?;
    post.attach_tags(["a", "b", "c"]).await?;
    post.attach_tags_of_type("color", ["red", "blue"]).await?;

    post.detach_tags("b").await?;
    assert_eq!(post.tag_names().await?, ["a", "c"]);
    assert!(find_tag("b", None).await?.is_some());

    post.sync_tags_of_type("color", ["green", "red"]).await?;
    assert_eq!(post.tag_names_of_type("color").await?, ["red", "green"]);
    assert_eq!(post.tag_names().await?, ["a", "c"]);

    post.sync_tags("z").await?;
    let all = post.tags().await?;
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].name, "z");

    post.detach_all_tags().await?;
    assert!(post.tags().await?.is_empty());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn tags_of_one_model_type_dont_leak_into_another(_app: Application) -> laravel::Result<()> {
    let post = create!(Post { title: "Same key" }).await?;
    let video = create!(Video {
        id: post.id,
        title: "Same key"
    })
    .await?;

    post.attach_tags("go").await?;

    assert!(video.tag_names().await?.is_empty());
    assert!(Video::query().scope(with_any_tags("go")).get().await?.is_empty());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn query_scopes(_app: Application) -> laravel::Result<()> {
    let go = create!(Post { title: "Go" }).await?;
    let both = create!(Post { title: "Both" }).await?;
    let none = create!(Post { title: "None" }).await?;
    let colored = create!(Post { title: "Colored" }).await?;
    go.attach_tags("go").await?;
    both.attach_tags(["go", "rust"]).await?;
    colored.attach_tags_of_type("color", "go").await?;

    let sorted = |mut ids: Vec<i64>| {
        ids.sort_unstable();
        ids
    };

    let found = Post::query().scope(with_any_tags(["go", "rust"])).get().await?;
    assert_eq!(keys(&found), sorted(vec![go.id, both.id]));

    let found = Post::query().scope(with_all_tags(["go", "rust"])).get().await?;
    assert_eq!(keys(&found), [both.id]);

    let found = Post::query().scope(without_tags("rust")).get().await?;
    assert_eq!(keys(&found), sorted(vec![go.id, none.id, colored.id]));

    let found = Post::query().scope(with_any_tags_of_type("color", "go")).get().await?;
    assert_eq!(keys(&found), [colored.id]);

    let found = Post::query().scope(with_tags_of_type("color")).get().await?;
    assert_eq!(keys(&found), [colored.id]);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn ordering_tags(_app: Application) -> laravel::Result<()> {
    let sizes = find_or_create_many(["small", "medium", "large"], Some("size")).await?;

    set_order([sizes[2].id, sizes[0].id, sizes[1].id]).await?;
    let names: Vec<String> = tags_of_type(Some("size"))
        .await?
        .into_iter()
        .map(|tag| tag.name)
        .collect();
    assert_eq!(names, ["large", "small", "medium"]);

    let ordered = tags_of_type(Some("size")).await?;
    swap_order(&ordered[0], &ordered[1]).await?;
    let names: Vec<String> = tags_of_type(Some("size"))
        .await?
        .into_iter()
        .map(|tag| tag.name)
        .collect();
    assert_eq!(names, ["small", "large", "medium"]);

    let matching = Tag::query().filter(Tag::containing("edi")).get().await?;
    assert_eq!(matching.len(), 1);
    assert_eq!(matching[0].name, "medium");

    Ok(())
}

#[test]
fn an_unknown_key_type_stops_the_application() {
    let error = common::configure()
        .with_env("TAGS_KEY_TYPE", "bigint")
        .try_create()
        .err()
        .expect("an unknown key type should stop the application");

    assert!(error.to_string().contains("TAGS_KEY_TYPE"), "got {error}");
}
