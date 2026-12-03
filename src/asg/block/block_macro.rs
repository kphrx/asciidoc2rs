use super::{Block, BlockInfo};
use crate::asg::Inlines;
use serde::{Deserialize, Serialize};
use serde_with_macros::skip_serializing_none;

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "name", rename_all = "lowercase")]
pub enum BlockMacro {
    Audio(MacroBody),
    Video(MacroBody),
    Image(MacroBody),
    Toc(MacroBody),
}
impl BlockMacro {
    fn new_audio(target: String) -> Self {
        Self::Audio(MacroBody::new_with_target(target))
    }

    fn new_video(target: String) -> Self {
        Self::Video(MacroBody::new_with_target(target))
    }

    fn new_image(target: String) -> Self {
        Self::Image(MacroBody::new_with_target(target))
    }

    fn new_toc() -> Self {
        Self::Toc(MacroBody::new())
    }
}

#[skip_serializing_none]
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "form", rename = "macro")]
pub struct MacroBody {
    #[serde(flatten)]
    info: BlockInfo,
    title: Option<Inlines>,
    pub(crate) target: Option<String>,
}
impl MacroBody {
    fn new() -> Self {
        Self {
            info: BlockInfo {
                id: None,
                reftext: None,
                metadata: None,
                location: None,
            },
            title: None,
            target: None,
        }
    }
    fn new_with_target(target: String) -> Self {
        Self {
            info: BlockInfo {
                id: None,
                reftext: None,
                metadata: None,
                location: None,
            },
            title: None,
            target: Some(target),
        }
    }
}

impl Block {
    pub(crate) fn new_audio(target: String) -> Self {
        Self::Macro(BlockMacro::new_audio(target))
    }

    pub(crate) fn new_video(target: String) -> Self {
        Self::Macro(BlockMacro::new_video(target))
    }

    pub(crate) fn new_image(target: String) -> Self {
        Self::Macro(BlockMacro::new_image(target))
    }

    pub(crate) fn new_toc() -> Self {
        Self::Macro(BlockMacro::new_toc())
    }
}
