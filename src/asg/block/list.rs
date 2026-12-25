use super::{Block, BlockInfo, NonSectionBlockBody};
use crate::asg::{Inlines, NonEmptyVec};
use serde::{Deserialize, Serialize};
use serde_with_macros::skip_serializing_none;

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "variant", rename_all = "lowercase")]
pub enum List {
    Callout(ListBody),
    Ordered(ListBody),
    Unordered(ListBody),
}
#[skip_serializing_none]
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "name", rename = "list")]
pub struct ListBody {
    #[serde(flatten)]
    info: BlockInfo,
    title: Option<Inlines>,
    pub marker: String,
    pub items: NonEmptyVec<ListItem>,
}
impl List {
    fn new_callout(marker: String, items: Vec<ListItem>) -> Result<Self, String> {
        NonEmptyVec::try_from(items).map(|i| {
            Self::Callout(ListBody {
                info: BlockInfo {
                    id: None,
                    reftext: None,
                    metadata: None,
                    location: None,
                },
                title: None,
                marker,
                items: i,
            })
        })
    }

    fn new_ordered(marker: String, items: Vec<ListItem>) -> Result<Self, String> {
        NonEmptyVec::try_from(items).map(|i| {
            Self::Ordered(ListBody {
                info: BlockInfo {
                    id: None,
                    reftext: None,
                    metadata: None,
                    location: None,
                },
                title: None,
                marker,
                items: i,
            })
        })
    }

    fn new_unordered(marker: String, items: Vec<ListItem>) -> Result<Self, String> {
        NonEmptyVec::try_from(items).map(|i| {
            Self::Unordered(ListBody {
                info: BlockInfo {
                    id: None,
                    reftext: None,
                    metadata: None,
                    location: None,
                },
                title: None,
                marker,
                items: i,
            })
        })
    }
}

#[skip_serializing_none]
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "name", rename = "listItem")]
pub struct ListItem {
    #[serde(flatten)]
    info: BlockInfo,
    title: Option<Inlines>,
    marker: String,
    pub principal: Inlines,
    pub blocks: Option<NonSectionBlockBody>,
}
impl ListItem {
    pub(crate) fn new_with_blocks(
        marker: String,
        principal: String,
        blocks: Option<Vec<Block>>,
    ) -> Self {
        Self {
            info: BlockInfo {
                id: None,
                reftext: None,
                metadata: None,
                location: None,
            },
            title: None,
            marker,
            principal: Inlines::new_with_text(&principal),
            blocks: blocks.map(NonSectionBlockBody),
        }
    }
}

impl Block {
    pub(crate) fn new_callout_list(marker: String, items: Vec<ListItem>) -> Result<Self, String> {
        List::new_callout(marker, items).map(Self::List)
    }
    pub(crate) fn new_ordered_list(marker: String, items: Vec<ListItem>) -> Result<Self, String> {
        List::new_ordered(marker, items).map(Self::List)
    }
    pub(crate) fn new_unordered_list(marker: String, items: Vec<ListItem>) -> Result<Self, String> {
        List::new_unordered(marker, items).map(Self::List)
    }
}
