use serde::{Deserialize, Serialize};
use serde_with_macros::skip_serializing_none;

use super::NonSectionBlockBody;
use crate::asg::block::Block;
use crate::asg::{Inlines, Location, NodeType, NonEmptyVec};

#[skip_serializing_none]
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "name", rename = "dlist")]
pub struct Dlist {
    #[serde(rename = "type")]
    node_type: NodeType,
    pub marker: String,
    title: Option<Inlines>,
    location: Option<Location>,
    pub items: NonEmptyVec<DlistItem>,
}
impl Dlist {
    fn new(marker: String, items: Vec<DlistItem>) -> Result<Self, String> {
        NonEmptyVec::try_from(items).map(|i| Self {
            node_type: NodeType::Block,
            marker,
            title: None,
            location: None,
            items: i,
        })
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

impl Block {
    pub(crate) fn new_description_list(
        marker: String,
        items: Vec<DlistItem>,
    ) -> Result<Self, String> {
        Dlist::new(marker, items).map(Self::Dlist)
    }
}
