//! Lists of tag names.

/// One or more tag names.
///
/// Every method that takes names accepts a single name or a list, so both of these work:
///
/// ```no_run
/// use crenspire_tags::HasTags;
/// # use laravel::model::model;
/// # #[model] pub struct Post { pub id: i64 }
///
/// # async fn example(post: Post) -> laravel::Result<()> {
/// post.attach_tags("go").await?;
/// post.attach_tags(["go", "laravel"]).await?;
/// # Ok(()) }
/// ```
pub trait IntoNames {
    /// Returns the names.
    fn into_names(self) -> Vec<String>;
}

impl IntoNames for &str {
    fn into_names(self) -> Vec<String> {
        vec![self.to_owned()]
    }
}

impl IntoNames for String {
    fn into_names(self) -> Vec<String> {
        vec![self]
    }
}

impl IntoNames for &String {
    fn into_names(self) -> Vec<String> {
        vec![self.clone()]
    }
}

impl<T: AsRef<str>, const N: usize> IntoNames for [T; N] {
    fn into_names(self) -> Vec<String> {
        self.iter().map(|name| name.as_ref().to_owned()).collect()
    }
}

impl<T: AsRef<str>, const N: usize> IntoNames for &[T; N] {
    fn into_names(self) -> Vec<String> {
        self.as_slice().into_names()
    }
}

impl<T: AsRef<str>> IntoNames for &[T] {
    fn into_names(self) -> Vec<String> {
        self.iter().map(|name| name.as_ref().to_owned()).collect()
    }
}

impl<T: AsRef<str>> IntoNames for Vec<T> {
    fn into_names(self) -> Vec<String> {
        self.as_slice().into_names()
    }
}

impl<T: AsRef<str>> IntoNames for &Vec<T> {
    fn into_names(self) -> Vec<String> {
        self.as_slice().into_names()
    }
}

/// Returns `names` sorted, without duplicates.
/// Returns `names` without blanks and repeats, in their order.
pub(crate) fn clean(names: Vec<String>) -> Vec<String> {
    let mut kept: Vec<String> = Vec::with_capacity(names.len());
    for name in names {
        if !name.is_empty() && !kept.contains(&name) {
            kept.push(name);
        }
    }
    kept
}
