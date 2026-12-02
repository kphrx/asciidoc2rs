use serde::{Deserialize, Serialize};
use serde_with_macros::skip_serializing_none;

use super::NonSectionBlockBody;
use crate::asg::{Inlines, Location, NodeType, NonEmptyVec};

#[skip_serializing_none]
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "name", rename_all = "lowercase")]
pub enum AnyList {
    List {
        #[serde(rename = "type")]
        node_type: NodeType,
        variant: ListVariant,
        marker: String,
        title: Option<Inlines>,
        location: Option<Location>,
        items: NonEmptyVec<ListItem>,
    },
    Dlist {
        #[serde(rename = "type")]
        node_type: NodeType,
        marker: String,
        title: Option<Inlines>,
        location: Option<Location>,
        items: NonEmptyVec<DlistItem>,
    },
}
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "lowercase")]
pub enum ListVariant {
    Callout,
    Ordered,
    Unordered,
}
impl AnyList {
    pub(crate) fn new_callout_list(marker: String, items: Vec<ListItem>) -> Result<Self, String> {
        let items = NonEmptyVec::try_from(items)?;

        Ok(Self::List {
            node_type: NodeType::Block,
            variant: ListVariant::Callout,
            marker,
            title: None,
            location: None,
            items,
        })
    }

    pub(crate) fn new_ordered_list(marker: String, items: Vec<ListItem>) -> Result<Self, String> {
        let items = NonEmptyVec::try_from(items)?;

        Ok(Self::List {
            node_type: NodeType::Block,
            variant: ListVariant::Ordered,
            marker,
            title: None,
            location: None,
            items,
        })
    }

    pub(crate) fn new_unordered_list(marker: String, items: Vec<ListItem>) -> Result<Self, String> {
        let items = NonEmptyVec::try_from(items)?;

        Ok(Self::List {
            node_type: NodeType::Block,
            variant: ListVariant::Unordered,
            marker,
            title: None,
            location: None,
            items,
        })
    }

    pub(crate) fn new_description_list(
        marker: String,
        items: Vec<DlistItem>,
    ) -> Result<Self, String> {
        let items = NonEmptyVec::try_from(items)?;

        Ok(Self::Dlist {
            node_type: NodeType::Block,
            marker,
            title: None,
            location: None,
            items,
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

#[skip_serializing_none]
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "name", rename = "dlistItem")]
pub struct DlistItem {
    #[serde(rename = "type")]
    node_type: NodeType,
    marker: String,
    pub principal: Option<Inlines>,
    blocks: Option<Vec<NonSectionBlockBody>>,
    location: Option<Location>,
    terms: NonEmptyVec<Inlines>,
}
impl DlistItem {
    pub(crate) fn new_with_blocks(
        marker: String,
        terms: Vec<String>,
        principal: Option<String>,
        blocks: Option<Vec<NonSectionBlockBody>>,
    ) -> Result<Self, String> {
        let t: Vec<Inlines> = terms
            .into_iter()
            .map(|t| Inlines::new_with_text(&t))
            .collect();

        Ok(Self {
            node_type: NodeType::Block,
            marker,
            principal: principal.map(|p| Inlines::new_with_text(&p)),
            blocks,
            location: None,
            terms: NonEmptyVec::try_from(t)?,
        })
    }
}
