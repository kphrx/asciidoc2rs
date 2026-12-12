use super::BlockInfo;
use crate::asg::Inlines;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "name", rename = "heading")]
pub struct DiscreteHeading {
    #[serde(flatten)]
    info: BlockInfo,
    pub title: Inlines,
    pub level: usize,
}
impl DiscreteHeading {
    pub(crate) fn new(level: usize, heading: &str) -> Self {
        Self {
            info: BlockInfo {
                id: None,
                reftext: None,
                metadata: None,
                location: None,
            },
            title: Inlines::new_with_text(heading),
            level,
        }
    }
}
