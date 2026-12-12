use super::{Block, BlockInfo};
use crate::asg::Inlines;
use serde::{Deserialize, Serialize};
use serde_with_macros::skip_serializing_none;

#[skip_serializing_none]
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "variant", rename_all = "lowercase")]
pub enum Break {
    Page(BreakInfo),
    Thematic(BreakInfo),
}
impl Break {
    fn new_page() -> Self {
        Self::Page(BreakInfo {
            info: BlockInfo {
                id: None,
                reftext: None,
                metadata: None,
                location: None,
            },
            title: None,
        })
    }

    fn new_thematic() -> Self {
        Self::Thematic(BreakInfo {
            info: BlockInfo {
                id: None,
                reftext: None,
                metadata: None,
                location: None,
            },
            title: None,
        })
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "name", rename = "break")]
pub struct BreakInfo {
    #[serde(flatten)]
    info: BlockInfo,
    title: Option<Inlines>,
}

impl Block {
    pub fn new_page_break() -> Self {
        Self::Break(Break::new_page())
    }

    pub fn new_thematic_break() -> Self {
        Self::Break(Break::new_thematic())
    }
}
