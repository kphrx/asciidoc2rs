use super::{BlockInfo, SectionBody};
use crate::asg::{Inlines, Location, NonEmptyVec};
use serde::{Deserialize, Serialize};
use serde_with_macros::skip_serializing_none;

use std::collections::HashMap;

#[skip_serializing_none]
#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "name", rename = "document")]
pub struct Document {
    #[serde(flatten)]
    info: BlockInfo,
    #[serde(flatten)]
    pub header: Option<DocumentHeader>,
    #[serde(default)]
    pub blocks: SectionBody,
}
impl Document {
    pub(crate) fn new_with_header(header: Option<DocumentHeader>) -> Self {
        Self {
            info: BlockInfo {
                id: None,
                reftext: None,
                metadata: None,
                location: None,
            },
            header,
            blocks: Default::default(),
        }
    }
}

#[skip_serializing_none]
#[derive(Serialize, Deserialize, Debug, Default, Clone)]
pub struct DocumentHeader {
    pub header: Option<TitleAndAuthors>,
    pub attributes: HashMap<String, Option<String>>,
}
#[skip_serializing_none]
#[derive(Serialize, Deserialize, Debug, Default, Clone)]
pub struct TitleAndAuthors {
    pub title: Option<Inlines>,
    pub authors: Option<NonEmptyVec<Author>>,
    #[cfg_attr(not(feature = "location"), serde(skip_serializing))]
    pub(crate) location: Option<Location>,
}
#[skip_serializing_none]
#[derive(Serialize, Deserialize, Debug, Default, Clone)]
pub struct Author {
    pub fullname: Option<String>,
    pub(crate) initials: Option<String>,
    pub(crate) firstname: Option<String>,
    pub(crate) middlename: Option<String>,
    pub(crate) lastname: Option<String>,
    pub address: Option<String>,
}
