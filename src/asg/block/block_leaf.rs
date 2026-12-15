use super::{Block, BlockInfo};
use crate::asg::{Inlines, Location};
use serde::{Deserialize, Serialize};
use serde_with_macros::skip_serializing_none;

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "name", rename_all = "lowercase")]
pub enum LeafBlock {
    Listing(LeafBody),
    Literal(LeafBody),
    Paragraph(LeafBody),
    Pass(LeafBody),
    Stem(LeafBody),
    Verse(LeafBody),
}

impl LeafBlock {
    fn new_listing(text: &str) -> Self {
        Self::Listing(LeafBody::new_text(text))
    }

    fn new_delimited_listing(delimiter: String, text: &str) -> Self {
        Self::Listing(LeafBody::new_delimited_text(delimiter, text))
    }

    fn new_literal(text: &str) -> Self {
        Self::Literal(LeafBody::new_text(text))
    }

    fn new_delimited_literal(delimiter: String, text: &str) -> Self {
        Self::Literal(LeafBody::new_delimited_text(delimiter, text))
    }

    fn new_paragraph(text: &str, loc: Location) -> Self {
        if cfg!(feature = "location") {
            Self::Paragraph(LeafBody::new_text_with_location(text, loc))
        } else {
            Self::Paragraph(LeafBody::new_text(text))
        }
    }

    fn new_pass(text: &str) -> Self {
        Self::Pass(LeafBody::new_text(text))
    }

    fn new_delimited_pass(delimiter: String, text: &str) -> Self {
        Self::Pass(LeafBody::new_delimited_text(delimiter, text))
    }

    fn new_stem(text: &str) -> Self {
        Self::Stem(LeafBody::new_text(text))
    }

    fn new_delimited_stem(delimiter: String, text: &str) -> Self {
        Self::Stem(LeafBody::new_delimited_text(delimiter, text))
    }

    fn new_verse(text: &str) -> Self {
        Self::Verse(LeafBody::new_text(text))
    }

    fn new_delimited_verse(delimiter: String, text: &str) -> Self {
        Self::Verse(LeafBody::new_delimited_text(delimiter, text))
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "form", content = "delimiter", rename_all = "lowercase")]
pub(crate) enum LeafForm {
    Delimited(String),
    Indented,
    Paragraph,
}
#[skip_serializing_none]
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LeafBody {
    #[serde(flatten)]
    info: BlockInfo,
    title: Option<Inlines>,
    #[serde(flatten)]
    pub(crate) form: Option<LeafForm>,
    pub inlines: Inlines,
}

impl LeafBody {
    fn new_text(text: &str) -> Self {
        Self {
            info: BlockInfo {
                id: None,
                reftext: None,
                metadata: None,
                location: None,
            },
            title: None,
            form: None,
            inlines: Inlines::new_with_text(text),
        }
    }

    fn new_text_with_location(text: &str, loc: Location) -> Self {
        Self {
            info: BlockInfo {
                id: None,
                reftext: None,
                metadata: None,
                location: Some(loc),
            },
            title: None,
            form: None,
            inlines: Inlines::new_with_text(text),
        }
    }

    fn new_delimited_text(delimiter: String, text: &str) -> Self {
        Self {
            info: BlockInfo {
                id: None,
                reftext: None,
                metadata: None,
                location: None,
            },
            title: None,
            form: Some(LeafForm::Delimited(delimiter)),
            inlines: Inlines::new_with_text(text),
        }
    }
}

impl Block {
    pub(crate) fn new_listing(text: &str) -> Self {
        Self::Leaf(LeafBlock::new_listing(text))
    }

    pub(crate) fn new_delimited_listing(delimiter: String, text: &str) -> Self {
        Self::Leaf(LeafBlock::new_delimited_listing(delimiter, text))
    }

    pub(crate) fn new_literal(text: &str) -> Self {
        Self::Leaf(LeafBlock::new_literal(text))
    }

    pub(crate) fn new_delimited_literal(delimiter: String, text: &str) -> Self {
        Self::Leaf(LeafBlock::new_delimited_literal(delimiter, text))
    }

    pub(crate) fn new_paragraph(text: &str, loc: Location) -> Self {
        Self::Leaf(LeafBlock::new_paragraph(text, loc))
    }

    pub(crate) fn new_pass(text: &str) -> Self {
        Self::Leaf(LeafBlock::new_pass(text))
    }

    pub(crate) fn new_delimited_pass(delimiter: String, text: &str) -> Self {
        Self::Leaf(LeafBlock::new_delimited_pass(delimiter, text))
    }

    pub(crate) fn new_stem(text: &str) -> Self {
        Self::Leaf(LeafBlock::new_stem(text))
    }

    pub(crate) fn new_delimited_stem(delimiter: String, text: &str) -> Self {
        Self::Leaf(LeafBlock::new_delimited_stem(delimiter, text))
    }

    pub(crate) fn new_verse(text: &str) -> Self {
        Self::Leaf(LeafBlock::new_verse(text))
    }

    pub(crate) fn new_delimited_verse(delimiter: String, text: &str) -> Self {
        Self::Leaf(LeafBlock::new_delimited_verse(delimiter, text))
    }
}
