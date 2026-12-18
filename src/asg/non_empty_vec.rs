use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(try_from = "Vec<T>")]
pub struct NonEmptyVec<T>(Vec<T>);
impl<T> NonEmptyVec<T> {
    pub fn new(value: Vec<T>) -> Option<Self> {
        Self::try_from(value).ok()
    }

    pub const fn len(&self) -> usize {
        self.0.len()
    }

    pub const fn is_empty(&self) -> bool {
        false // self.0.is_empty()
    }

    pub const fn as_slice(&self) -> &[T] {
        self.0.as_slice()
    }
}
impl<T> TryFrom<Vec<T>> for NonEmptyVec<T> {
    type Error = String;

    fn try_from(value: Vec<T>) -> Result<Self, Self::Error> {
        if value.is_empty() {
            Err("sequence must contain at least one element".to_string())
        } else {
            Ok(Self(value))
        }
    }
}
impl<T> IntoIterator for NonEmptyVec<T> {
    type Item = <Vec<T> as IntoIterator>::Item;
    type IntoIter = <Vec<T> as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}
impl<T> FromIterator<T> for NonEmptyVec<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        Self(Vec::from_iter(iter))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;

    #[test]
    fn non_empty_vec() {
        let nev = NonEmptyVec::new(vec!["a"]);
        assert_matches!(nev, Some(NonEmptyVec(ref v)) if matches!(v.as_slice(), ["a"]));
        let unwrapped_nev = nev.unwrap();
        assert_matches!(unwrapped_nev.len(), 1);
        assert_matches!(unwrapped_nev.is_empty(), false);
    }

    #[test]
    fn empty_vec() {
        assert_matches!(NonEmptyVec::<()>::new(vec![]), None);
    }
}
