use serde::{Deserialize, Serialize};
use serde_with_macros::skip_serializing_none;

use super::NonSectionBlockBody;
use crate::asg::block::Block;
use crate::asg::{Inlines, Location, NodeType, NonEmptyVec};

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
    #[serde(rename = "type")]
    node_type: NodeType,
    pub marker: String,
    title: Option<Inlines>,
    location: Option<Location>,
    pub items: NonEmptyVec<ListItem>,
}
impl List {
    fn new_callout(marker: String, items: Vec<ListItem>) -> Result<Self, String> {
        NonEmptyVec::try_from(items).map(|i| {
            Self::Callout(ListBody {
                node_type: NodeType::Block,
                marker,
                title: None,
                location: None,
                items: i,
            })
        })
    }

    fn new_ordered(marker: String, items: Vec<ListItem>) -> Result<Self, String> {
        NonEmptyVec::try_from(items).map(|i| {
            Self::Ordered(ListBody {
                node_type: NodeType::Block,
                marker,
                title: None,
                location: None,
                items: i,
            })
        })
    }

    fn new_unordered(marker: String, items: Vec<ListItem>) -> Result<Self, String> {
        NonEmptyVec::try_from(items).map(|i| {
            Self::Unordered(ListBody {
                node_type: NodeType::Block,
                marker,
                title: None,
                location: None,
                items: i,
            })
        })
    }
}

#[skip_serializing_none]
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "name", rename = "listItem")]
pub struct ListItem {
    #[serde(rename = "type")]
    node_type: NodeType,
    marker: String,
    pub principal: Inlines,
    blocks: Option<Vec<NonSectionBlockBody>>,
    location: Option<Location>,
}
impl ListItem {
    pub(crate) fn new_with_blocks(
        marker: String,
        principal: &str,
        blocks: Option<Vec<NonSectionBlockBody>>,
    ) -> Self {
        Self {
            node_type: NodeType::Block,
            marker,
            principal: Inlines::new_with_text(principal),
            blocks,
            location: None,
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
