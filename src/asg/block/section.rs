use super::{BlockInfo, SectionBody, SectionOrBlock};
use crate::asg::Inlines;
use serde::{Deserialize, Serialize};
use serde_with_macros::skip_serializing_none;

#[skip_serializing_none]
#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "name", rename = "section")]
pub struct Section {
    #[serde(flatten)]
    info: BlockInfo,
    pub title: Inlines,
    pub level: usize,
    pub blocks: SectionBody,
}
impl Section {
    pub(crate) fn new_with_blocks(
        level: usize,
        heading: &str,
        blocks: Vec<SectionOrBlock>,
    ) -> Self {
        Self {
            info: BlockInfo {
                id: None,
                reftext: None,
                metadata: None,
                location: None,
            },
            title: Inlines::new_with_text(heading),
            level,
            blocks: SectionBody(blocks),
        }
    }
}
