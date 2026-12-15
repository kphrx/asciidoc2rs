mod block_break;
mod block_leaf;
mod block_macro;
mod block_parent;
mod description_list;
mod discrete_heading;
mod document;
mod list;
mod section;
use super::{Inlines, Location};
pub use block_break::*;
pub use block_leaf::*;
pub use block_macro::*;
pub use block_parent::*;
pub use description_list::*;
pub use discrete_heading::*;
pub use document::*;
pub use list::*;
pub use section::*;
use serde::{Deserialize, Serialize};
use serde_with_macros::skip_serializing_none;
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Debug, Default)]
pub struct SectionBody(pub Vec<SectionOrBlock>);
#[derive(Serialize, Deserialize, Debug)]
#[serde(untagged)]
pub enum SectionOrBlock {
    Section(Box<Section>),
    Block(Box<Block>),
}
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NonSectionBlockBody(pub Vec<Block>);

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(untagged)]
pub enum Block {
    Parent(ParentBlock),
    Leaf(LeafBlock),
    Macro(BlockMacro),
    Break(Break),
    Heading(DiscreteHeading),
    List(List),
    Dlist(Dlist),
}

#[skip_serializing_none]
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "type", rename = "block")]
pub struct BlockInfo {
    id: Option<String>,
    reftext: Option<Inlines>,
    metadata: Option<BlockMetadata>,
    #[cfg_attr(not(feature = "location"), serde(skip_serializing))]
    location: Option<Location>,
}

#[skip_serializing_none]
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BlockMetadata {
    #[serde(default)]
    attributes: HashMap<String, String>,
    #[serde(default)]
    options: Vec<String>,
    #[serde(default)]
    roles: Vec<String>,
    #[cfg_attr(not(feature = "location"), serde(skip_serializing))]
    location: Option<Location>,
}
