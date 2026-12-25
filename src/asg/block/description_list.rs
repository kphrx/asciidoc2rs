use super::{Block, BlockInfo, NonSectionBlockBody};
use crate::asg::{Inlines, NonEmptyVec};
use serde::{Deserialize, Serialize};
use serde_with_macros::skip_serializing_none;

#[skip_serializing_none]
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "name", rename = "dlist")]
pub struct Dlist {
    #[serde(flatten)]
    info: BlockInfo,
    title: Option<Inlines>,
    pub marker: String,
    pub items: NonEmptyVec<DlistItem>,
}
impl Dlist {
    fn new(marker: String, items: Vec<DlistItem>) -> Result<Self, String> {
        NonEmptyVec::try_from(items).map(|i| Self {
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
    }
}

#[skip_serializing_none]
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "name", rename = "dlistItem")]
pub struct DlistItem {
    #[serde(flatten)]
    info: BlockInfo,
    title: Option<Inlines>,
    marker: String,
    pub principal: Option<Inlines>,
    blocks: Option<NonSectionBlockBody>,
    terms: NonEmptyVec<Inlines>,
}
impl DlistItem {
    pub(crate) fn new_with_blocks(
        marker: String,
        terms: Vec<String>,
        principal: Option<String>,
        blocks: Option<Vec<Block>>,
    ) -> Result<Self, String> {
        let t: Vec<Inlines> = terms
            .into_iter()
            .map(|t| Inlines::new_with_text(&t))
            .collect();

        Ok(Self {
            info: BlockInfo {
                id: None,
                reftext: None,
                metadata: None,
                location: None,
            },
            title: None,
            marker,
            principal: principal.map(|p| Inlines::new_with_text(&p)),
            blocks: blocks.map(NonSectionBlockBody),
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
