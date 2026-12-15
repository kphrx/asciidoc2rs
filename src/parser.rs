use crate::asg::block::{
    Block, DiscreteHeading, DlistItem, ListItem, NonSectionBlockBody, Section, SectionOrBlock,
};
use crate::asg::{Location, LocationBoundary};
use crate::{LineInput, LineKind};
use std::collections::HashMap;
use std::mem;

#[derive(Debug, Default)]
pub(crate) enum HeaderParser {
    #[default]
    Line,
    AuthorLine,
    RevisionLine,
    Wrapped(String, String),
}
impl HeaderParser {
    pub(crate) fn parse_line(&mut self, input: LineInput) -> Result<HeaderLineKind, String> {
        match self {
            Self::Line => match input.kind {
                LineKind::Empty => Ok(HeaderLineKind::End),
                LineKind::CommentMarker => Ok(HeaderLineKind::Comment),
                LineKind::ClearDocumentAttribute(attr_name) => {
                    let name = attr_name.to_lowercase();
                    Ok(HeaderLineKind::ClearAttribute(name))
                }
                LineKind::UnsetDocumentAttribute(attr_name) => {
                    let name = attr_name.to_lowercase();
                    Ok(HeaderLineKind::UnsetAttribute(name))
                }
                LineKind::BooleanDocumentAttribute(attr_name) => {
                    let name = attr_name.to_lowercase();
                    Ok(HeaderLineKind::Attribute(name, "".to_string()))
                }
                LineKind::DocumentAttribute(attr_name, attr_value) => {
                    let name = attr_name.to_lowercase();
                    if let Some(wrapped_value) = attr_value.strip_suffix(" + \\") {
                        *self = Self::Wrapped(name, format!("{}\n", wrapped_value));
                        Ok(HeaderLineKind::Wrap)
                    } else if let Some(wrapped_value) = attr_value.strip_suffix(" \\") {
                        *self = Self::Wrapped(name, format!("{} ", wrapped_value));
                        Ok(HeaderLineKind::Wrap)
                    } else {
                        Ok(HeaderLineKind::Attribute(name, attr_value))
                    }
                }
                LineKind::HeadingMarker { level: 0, title } => {
                    *self = Self::AuthorLine;
                    Ok(HeaderLineKind::Title(
                        title.clone(),
                        LineKind::HeadingMarker { level: 0, title },
                    ))
                }
                line_kind => Ok(HeaderLineKind::NotHeader(line_kind)),
            },
            Self::AuthorLine => match input.kind {
                LineKind::Empty => {
                    *self = Self::Line;
                    Ok(HeaderLineKind::End)
                }
                LineKind::CommentMarker => Ok(HeaderLineKind::Comment),
                LineKind::ClearDocumentAttribute(attr_name) => {
                    *self = Self::Line;
                    let name = attr_name.to_lowercase();
                    Ok(HeaderLineKind::ClearAttribute(name))
                }
                LineKind::UnsetDocumentAttribute(attr_name) => {
                    *self = Self::Line;
                    let name = attr_name.to_lowercase();
                    Ok(HeaderLineKind::UnsetAttribute(name))
                }
                LineKind::BooleanDocumentAttribute(attr_name) => {
                    *self = Self::Line;
                    let name = attr_name.to_lowercase();
                    Ok(HeaderLineKind::Attribute(name, "".to_string()))
                }
                LineKind::DocumentAttribute(attr_name, attr_value) => {
                    let name = attr_name.to_lowercase();
                    if let Some(wrapped_value) = attr_value.strip_suffix(" + \\") {
                        *self = Self::Wrapped(name, format!("{}\n", wrapped_value));
                        Ok(HeaderLineKind::Wrap)
                    } else if let Some(wrapped_value) = attr_value.strip_suffix(" \\") {
                        *self = Self::Wrapped(name, format!("{} ", wrapped_value));
                        Ok(HeaderLineKind::Wrap)
                    } else {
                        *self = Self::Line;
                        Ok(HeaderLineKind::Attribute(name, attr_value))
                    }
                }
                _ => {
                    *self = Self::RevisionLine;
                    Ok(HeaderLineKind::Authors(Self::parse_author_line(input.raw)?))
                }
            },
            Self::RevisionLine => match input.kind {
                LineKind::Empty => {
                    *self = Self::Line;
                    Ok(HeaderLineKind::End)
                }
                LineKind::CommentMarker => Ok(HeaderLineKind::Comment),
                LineKind::ClearDocumentAttribute(attr_name) => {
                    *self = Self::Line;
                    let name = attr_name.to_lowercase();
                    Ok(HeaderLineKind::ClearAttribute(name))
                }
                LineKind::UnsetDocumentAttribute(attr_name) => {
                    *self = Self::Line;
                    let name = attr_name.to_lowercase();
                    Ok(HeaderLineKind::UnsetAttribute(name))
                }
                LineKind::BooleanDocumentAttribute(attr_name) => {
                    *self = Self::Line;
                    let name = attr_name.to_lowercase();
                    Ok(HeaderLineKind::Attribute(name, "".to_string()))
                }
                LineKind::DocumentAttribute(attr_name, attr_value) => {
                    let name = attr_name.to_lowercase();
                    if let Some(wrapped_value) = attr_value.strip_suffix(" + \\") {
                        *self = Self::Wrapped(name, format!("{}\n", wrapped_value));
                        Ok(HeaderLineKind::Wrap)
                    } else if let Some(wrapped_value) = attr_value.strip_suffix(" \\") {
                        *self = Self::Wrapped(name, format!("{} ", wrapped_value));
                        Ok(HeaderLineKind::Wrap)
                    } else {
                        *self = Self::Line;
                        Ok(HeaderLineKind::Attribute(name, attr_value))
                    }
                }
                _ => {
                    *self = Self::Line;
                    Self::parse_revision_line(input.raw)
                }
            },
            Self::Wrapped(name, value) => {
                if let Some(wrapped_value) = input.raw.strip_suffix(" + \\") {
                    value.push_str(wrapped_value);
                    value.push('\n');
                    Ok(HeaderLineKind::Wrap)
                } else if let Some(wrapped_value) = input.raw.strip_suffix(" \\") {
                    value.push_str(wrapped_value);
                    value.push(' ');
                    Ok(HeaderLineKind::Wrap)
                } else {
                    value.push_str(input.raw);
                    let result = HeaderLineKind::Attribute(name.to_string(), value.to_string());
                    *self = Self::Line;
                    Ok(result)
                }
            }
        }
    }

    fn parse_author_line(line: &str) -> Result<Vec<Author>, String> {
        line.split_terminator(';')
            .map(|a| match a.split_once(" <") {
                Some((a, e)) => {
                    if let Some(email) = e.strip_suffix('>') {
                        Ok(Author {
                            fullname: a.trim().to_string(),
                            email: Some(email.to_owned()),
                        })
                    } else {
                        Err("invalid author format".to_string())
                    }
                }
                None => Ok(Author {
                    fullname: a.trim().to_string(),
                    email: None,
                }),
            })
            .collect()
    }

    fn parse_revision_line(line: &str) -> Result<HeaderLineKind, String> {
        match line.split_once(", ") {
            None => match line.split_once(": ") {
                None => {
                    if let Some(number) = line.strip_prefix('v') {
                        if number.contains(|c: char| c.is_ascii_digit()) {
                            Ok(HeaderLineKind::Revision(
                                number
                                    .trim_start_matches(|c: char| !c.is_ascii_digit())
                                    .trim_end()
                                    .to_string(),
                                None,
                                None,
                            ))
                        } else {
                            Err("invalid revision format".to_string())
                        }
                    } else {
                        Err("invalid revision format".to_string())
                    }
                }
                Some((n, r)) => {
                    if n.contains(|c: char| c.is_ascii_digit()) {
                        Ok(HeaderLineKind::Revision(
                            n.trim_start_matches(|c: char| !c.is_ascii_digit())
                                .trim_end()
                                .to_string(),
                            None,
                            Some(r.to_string()),
                        ))
                    } else {
                        Err("invalid revision format".to_string())
                    }
                }
            },
            Some((n, d)) => {
                if n.contains(|c: char| c.is_ascii_digit()) {
                    match d.split_once(": ") {
                        None => Ok(HeaderLineKind::Revision(
                            n.trim_start_matches(|c: char| !c.is_ascii_digit())
                                .trim_end()
                                .to_string(),
                            Some(d.to_string()),
                            None,
                        )),
                        Some((d, r)) => Ok(HeaderLineKind::Revision(
                            n.trim_start_matches(|c: char| !c.is_ascii_digit())
                                .trim_end()
                                .to_string(),
                            Some(d.to_string()),
                            Some(r.to_string()),
                        )),
                    }
                } else {
                    Err("invalid revision format".to_string())
                }
            }
        }
    }
}

#[derive(Debug)]
pub(crate) enum HeaderLineKind {
    NotHeader(LineKind),
    End,
    Comment,
    Title(String, LineKind),
    Authors(Vec<Author>),
    Revision(String, Option<String>, Option<String>),
    Attribute(String, String),
    UnsetAttribute(String),
    ClearAttribute(String),
    Wrap,
}

#[derive(Debug)]
pub(crate) struct Author {
    pub(crate) fullname: String,
    pub(crate) email: Option<String>,
}

#[derive(Debug, Default)]
pub(crate) enum SectionParser {
    #[default]
    Line,
    Attributed(Box<[String]>, HashMap<String, String>, String),
    MasqueradingParent(
        ParentVariant,
        Box<[String]>,
        HashMap<String, String>,
        String,
    ),
    MasqueradingLeaf(LeafVariant, Box<[String]>, HashMap<String, String>, String),
    MasqueradingComment(Box<[String]>, HashMap<String, String>, String),
    Paragraph(String, Location),
    AttributedParagraph(Box<[String]>, HashMap<String, String>, String),
    MasqueradingParagraph(LeafVariant, Box<[String]>, HashMap<String, String>, String),
    List(
        Box<ListParser>,
        ListVariant,
        Vec<ListItem>,
        String,
        String,
        Vec<Block>,
    ),
    Dlist(
        Box<DlistParser>,
        Vec<DlistItem>,
        String,
        Vec<String>,
        Option<String>,
        Vec<Block>,
    ),
    Section(Box<SectionParser>, usize, String, Vec<SectionOrBlock>),
    DelimitedComment(String),
    Delimited(Box<ParentParser>, ParentVariant, String, Vec<Block>),
    DelimitedLeaf(LeafVariant, String, Vec<String>),
    Break(BreakVariant, Location),
}
impl SectionParser {
    pub(crate) fn parse_line(
        &mut self,
        input: LineInput,
        level: usize,
        empty_count: usize,
    ) -> Result<SectionLineKind, String> {
        match self {
            Self::Line => match input.kind {
                LineKind::Empty => Ok(SectionLineKind::Skip),
                LineKind::CommentMarker => Ok(SectionLineKind::Comment),
                LineKind::CommentDelimiter(delimiter) => {
                    *self = Self::DelimitedComment(delimiter);
                    Ok(SectionLineKind::Comment)
                }
                LineKind::HeadingMarker { level: l, title } => {
                    if level >= l {
                        Ok(SectionLineKind::End(l, title))
                    } else if level + 1 == l {
                        *self = Self::Section(Default::default(), l, title, Vec::with_capacity(0));
                        Ok(SectionLineKind::Nest)
                    } else {
                        Err("cannot skip section level".to_string())
                    }
                }
                LineKind::AttributeLine(positional, named) => {
                    *self = match positional.first().map(String::as_str) {
                        Some("CAUTION") => Self::MasqueradingParent(
                            ParentVariant::Caution,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),
                        Some("IMPORTANT") => Self::MasqueradingParent(
                            ParentVariant::Important,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),
                        Some("NOTE") => Self::MasqueradingParent(
                            ParentVariant::Note,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),
                        Some("TIP") => Self::MasqueradingParent(
                            ParentVariant::Tip,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),
                        Some("WARNING") => Self::MasqueradingParent(
                            ParentVariant::Warning,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),
                        Some("example") => Self::MasqueradingParent(
                            ParentVariant::Example,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),
                        Some("sidebar") => Self::MasqueradingParent(
                            ParentVariant::Sidebar,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),
                        Some("quote") => Self::MasqueradingParent(
                            ParentVariant::Quote,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),
                        Some("open") => Self::MasqueradingParent(
                            ParentVariant::Open,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),

                        Some("listing") => Self::MasqueradingLeaf(
                            LeafVariant::Listing,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),
                        Some("literal") => Self::MasqueradingLeaf(
                            LeafVariant::Literal,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),
                        Some("pass") => Self::MasqueradingLeaf(
                            LeafVariant::Passthrough,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),
                        Some("source") => Self::MasqueradingLeaf(
                            LeafVariant::Source,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),
                        Some("stem") => Self::MasqueradingLeaf(
                            LeafVariant::Stem,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),
                        Some("verse") => Self::MasqueradingLeaf(
                            LeafVariant::Verse,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),

                        Some("comment") => {
                            Self::MasqueradingComment(positional, named, input.raw.to_string())
                        }
                        _ => Self::Attributed(positional, named, input.raw.to_string()),
                    };
                    Ok(SectionLineKind::Nest)
                }
                LineKind::ExampleDelimiter(delimiter) => {
                    *self = Self::Delimited(
                        Default::default(),
                        ParentVariant::Example,
                        delimiter,
                        Vec::with_capacity(0),
                    );
                    Ok(SectionLineKind::Nest)
                }
                LineKind::SidebarDelimiter(delimiter) => {
                    *self = Self::Delimited(
                        Default::default(),
                        ParentVariant::Sidebar,
                        delimiter,
                        Vec::with_capacity(0),
                    );
                    Ok(SectionLineKind::Nest)
                }
                LineKind::QuoteDelimiter(delimiter) => {
                    *self = Self::Delimited(
                        Default::default(),
                        ParentVariant::Quote,
                        delimiter,
                        Vec::with_capacity(0),
                    );
                    Ok(SectionLineKind::Nest)
                }
                LineKind::OpenDelimiter(delimiter) => {
                    *self = Self::Delimited(
                        Default::default(),
                        ParentVariant::Open,
                        delimiter,
                        Vec::with_capacity(0),
                    );
                    Ok(SectionLineKind::Nest)
                }
                LineKind::ListingDelimiter(delimiter) => {
                    *self =
                        Self::DelimitedLeaf(LeafVariant::Listing, delimiter, Vec::with_capacity(0));
                    Ok(SectionLineKind::Nest)
                }
                LineKind::LiteralDelimiter(delimiter) => {
                    *self =
                        Self::DelimitedLeaf(LeafVariant::Literal, delimiter, Vec::with_capacity(0));
                    Ok(SectionLineKind::Nest)
                }
                LineKind::PassthroughDelimiter(delimiter) => {
                    *self = Self::DelimitedLeaf(
                        LeafVariant::Passthrough,
                        delimiter,
                        Vec::with_capacity(0),
                    );
                    Ok(SectionLineKind::Nest)
                }
                LineKind::UnorderedListMarker { marker, principal } => {
                    *self = Self::List(
                        Default::default(),
                        ListVariant::Unordered,
                        Vec::with_capacity(0),
                        marker,
                        principal,
                        Vec::with_capacity(0),
                    );
                    Ok(SectionLineKind::Nest)
                }
                LineKind::OrderedListMarker { marker, principal } => {
                    *self = Self::List(
                        Default::default(),
                        ListVariant::Ordered,
                        Vec::with_capacity(0),
                        marker,
                        principal,
                        Vec::with_capacity(0),
                    );
                    Ok(SectionLineKind::Nest)
                }
                LineKind::OffsetOrderedListMarker { offset, principal } => {
                    *self = Self::List(
                        Default::default(),
                        ListVariant::Ordered,
                        Vec::with_capacity(0),
                        format!("{}.", offset),
                        principal,
                        Vec::with_capacity(0),
                    );
                    Ok(SectionLineKind::Nest)
                }
                LineKind::CalloutListMarker { principal } => {
                    *self = Self::List(
                        Default::default(),
                        ListVariant::Callout,
                        Vec::with_capacity(0),
                        "<.>".to_string(),
                        principal,
                        Vec::with_capacity(0),
                    );
                    Ok(SectionLineKind::Nest)
                }
                LineKind::OffsetCalloutListMarker { offset, principal } => {
                    *self = Self::List(
                        Default::default(),
                        ListVariant::Callout,
                        Vec::with_capacity(0),
                        format!("<{}>", offset),
                        principal,
                        Vec::with_capacity(0),
                    );
                    Ok(SectionLineKind::Nest)
                }
                LineKind::DescriptionListMarker {
                    marker,
                    term,
                    principal,
                } => {
                    *self = Self::Dlist(
                        Default::default(),
                        Vec::with_capacity(0),
                        marker,
                        vec![term],
                        principal,
                        Vec::with_capacity(0),
                    );
                    Ok(SectionLineKind::Nest)
                }
                LineKind::BlockMacro(name, target, positional, named) => {
                    let block = match (name, target, positional.as_ref(), named) {
                        (n, t, _, _) if n == "image" && !t.is_empty() => Ok(Block::new_image(t)),
                        (n, t, _, _) if n == "video" && !t.is_empty() => Ok(Block::new_video(t)),
                        (n, t, _, _) if n == "audio" && !t.is_empty() => Ok(Block::new_audio(t)),
                        (n, t, [p], a)
                            if n == "toc" && t.is_empty() && p.is_empty() && a.is_empty() =>
                        {
                            Ok(Block::new_toc())
                        }
                        (n, _, _, _) if n == "toc" => Err(format!(
                            "table of contents macro not allow target and attributes: {}",
                            input.raw
                        )),
                        (n, t, _, _) => Err(format!("unsupported block macro: {}::{}[]", n, t)),
                    }?;
                    Ok(SectionLineKind::NestedEnd(SectionOrBlock::Block(Box::new(
                        block,
                    ))))
                }
                LineKind::PageBreak => {
                    if empty_count > 0 {
                        *self =
                            Self::Break(BreakVariant::Page, Location::new(input.number, input.raw));
                        Ok(SectionLineKind::Nest)
                    } else {
                        *self = Self::Paragraph(
                            input.raw.to_string(),
                            Location::new(input.number, input.raw),
                        );
                        Ok(SectionLineKind::Nest)
                    }
                }
                LineKind::ThematicBreak => {
                    if empty_count > 0 {
                        *self = Self::Break(
                            BreakVariant::Thematic,
                            Location::new(input.number, input.raw),
                        );
                        Ok(SectionLineKind::Nest)
                    } else {
                        *self = Self::Paragraph(
                            input.raw.to_string(),
                            Location::new(input.number, input.raw),
                        );
                        Ok(SectionLineKind::Nest)
                    }
                }
                LineKind::ClearDocumentAttribute(_)
                | LineKind::UnsetDocumentAttribute(_)
                | LineKind::BooleanDocumentAttribute(_)
                | LineKind::DocumentAttribute(_, _) => {
                    eprintln!("WARN: unsupported unset a document attribute in the body");
                    *self = Self::Paragraph(
                        input.raw.to_string(),
                        Location::new(input.number, input.raw),
                    );
                    Ok(SectionLineKind::Nest)
                }
                LineKind::Unknown | LineKind::InterruptingLine => {
                    *self = Self::Paragraph(
                        input.raw.to_string(),
                        Location::new(input.number, input.raw),
                    );
                    Ok(SectionLineKind::Nest)
                }
            },
            Self::Attributed(positional, named, _raw) => match input.kind {
                LineKind::Empty => {
                    *self = Self::Line;
                    Err("attribute lists deny?".to_string())
                }
                LineKind::CommentMarker => {
                    eprintln!("WARN: attributed comment line");
                    *self = Self::Line;
                    Ok(SectionLineKind::Comment)
                }
                LineKind::CommentDelimiter(delimiter) => {
                    eprintln!("WARN: attributed comment block");
                    *self = Self::DelimitedComment(delimiter);
                    Ok(SectionLineKind::Comment)
                }
                LineKind::ExampleDelimiter(delimiter) => {
                    *self = Self::Delimited(
                        Default::default(),
                        ParentVariant::Example,
                        delimiter,
                        Vec::with_capacity(0),
                    );
                    Ok(SectionLineKind::Nest)
                }
                LineKind::SidebarDelimiter(delimiter) => {
                    *self = Self::Delimited(
                        Default::default(),
                        ParentVariant::Sidebar,
                        delimiter,
                        Vec::with_capacity(0),
                    );
                    Ok(SectionLineKind::Nest)
                }
                LineKind::QuoteDelimiter(delimiter) => {
                    *self = Self::Delimited(
                        Default::default(),
                        ParentVariant::Quote,
                        delimiter,
                        Vec::with_capacity(0),
                    );
                    Ok(SectionLineKind::Nest)
                }
                LineKind::OpenDelimiter(delimiter) => {
                    *self = Self::Delimited(
                        Default::default(),
                        ParentVariant::Open,
                        delimiter,
                        Vec::with_capacity(0),
                    );
                    Ok(SectionLineKind::Nest)
                }
                LineKind::ListingDelimiter(delimiter) => {
                    *self =
                        Self::DelimitedLeaf(LeafVariant::Listing, delimiter, Vec::with_capacity(0));
                    Ok(SectionLineKind::Nest)
                }
                LineKind::LiteralDelimiter(delimiter) => {
                    *self =
                        Self::DelimitedLeaf(LeafVariant::Literal, delimiter, Vec::with_capacity(0));
                    Ok(SectionLineKind::Nest)
                }
                LineKind::PassthroughDelimiter(delimiter) => {
                    *self = Self::DelimitedLeaf(
                        LeafVariant::Passthrough,
                        delimiter,
                        Vec::with_capacity(0),
                    );
                    Ok(SectionLineKind::Nest)
                }
                LineKind::Unknown => {
                    *self = Self::AttributedParagraph(
                        mem::take(positional),
                        mem::take(named),
                        input.raw.to_string(),
                    );
                    Ok(SectionLineKind::Nest)
                }
                k => todo!("parse_line: SectionParser::{:?}: LineKind::{:?}", self, k),
            },
            Self::MasqueradingParent(variant, _positional, _named, _raw) => {
                match (input.kind, *variant) {
                    (LineKind::Empty, _) => {
                        *self = Self::Line;
                        Err("attribute lists deny?".to_string())
                    }
                    (LineKind::CommentMarker, _) => {
                        eprintln!("WARN: masquerading comment line?");
                        *self = Self::Line;
                        Ok(SectionLineKind::Comment)
                    }
                    (LineKind::CommentDelimiter(delimiter), _) => {
                        eprintln!("WARN: masquerading comment block?");
                        *self = Self::DelimitedComment(delimiter);
                        Ok(SectionLineKind::Comment)
                    }
                    (
                        LineKind::ExampleDelimiter(delimiter),
                        v @ (ParentVariant::Caution
                        | ParentVariant::Important
                        | ParentVariant::Note
                        | ParentVariant::Tip
                        | ParentVariant::Warning
                        | ParentVariant::Example),
                    ) => {
                        *self = Self::Delimited(
                            Default::default(),
                            v,
                            delimiter,
                            Vec::with_capacity(0),
                        );
                        Ok(SectionLineKind::Nest)
                    }
                    (LineKind::SidebarDelimiter(delimiter), ParentVariant::Sidebar) => {
                        *self = Self::Delimited(
                            Default::default(),
                            ParentVariant::Sidebar,
                            delimiter,
                            Vec::with_capacity(0),
                        );
                        Ok(SectionLineKind::Nest)
                    }
                    (LineKind::QuoteDelimiter(delimiter), ParentVariant::Quote) => {
                        *self = Self::Delimited(
                            Default::default(),
                            ParentVariant::Quote,
                            delimiter,
                            Vec::with_capacity(0),
                        );
                        Ok(SectionLineKind::Nest)
                    }
                    (LineKind::OpenDelimiter(delimiter), v) => {
                        *self = Self::Delimited(
                            Default::default(),
                            v,
                            delimiter,
                            Vec::with_capacity(0),
                        );
                        Ok(SectionLineKind::Nest)
                    }
                    (k, _) => todo!("parse_line: SectionParser::{:?}: LineKind::{:?}", self, k),
                }
            }
            Self::MasqueradingLeaf(variant, positional, named, _raw) => {
                match (input.kind, *variant) {
                    (LineKind::Empty, _) => {
                        *self = Self::Line;
                        Err("attribute lists deny?".to_string())
                    }
                    (LineKind::CommentMarker, _) => {
                        eprintln!("WARN: masquerading comment line?");
                        *self = Self::Line;
                        Ok(SectionLineKind::Comment)
                    }
                    (LineKind::CommentDelimiter(delimiter), _) => {
                        eprintln!("WARN: masquerading comment block?");
                        *self = Self::DelimitedComment(delimiter);
                        Ok(SectionLineKind::Comment)
                    }
                    (LineKind::QuoteDelimiter(delimiter), LeafVariant::Verse) => {
                        *self = Self::DelimitedLeaf(
                            LeafVariant::Verse,
                            delimiter,
                            Vec::with_capacity(0),
                        );
                        Ok(SectionLineKind::Nest)
                    }
                    (
                        LineKind::OpenDelimiter(delimiter),
                        v @ (LeafVariant::Listing
                        | LeafVariant::Source
                        | LeafVariant::Literal
                        | LeafVariant::Passthrough
                        | LeafVariant::Verse),
                    ) => {
                        *self = Self::DelimitedLeaf(v, delimiter, Vec::with_capacity(0));
                        Ok(SectionLineKind::Nest)
                    }
                    (
                        LineKind::ListingDelimiter(delimiter),
                        v @ (LeafVariant::Listing | LeafVariant::Source | LeafVariant::Literal),
                    ) => {
                        *self = Self::DelimitedLeaf(v, delimiter, Vec::with_capacity(0));
                        Ok(SectionLineKind::Nest)
                    }
                    (
                        LineKind::LiteralDelimiter(delimiter),
                        v @ (LeafVariant::Listing | LeafVariant::Literal),
                    ) => {
                        *self = Self::DelimitedLeaf(v, delimiter, Vec::with_capacity(0));
                        Ok(SectionLineKind::Nest)
                    }
                    (
                        LineKind::PassthroughDelimiter(delimiter),
                        v @ (LeafVariant::Passthrough | LeafVariant::Stem),
                    ) => {
                        *self = Self::DelimitedLeaf(v, delimiter, Vec::with_capacity(0));
                        Ok(SectionLineKind::Nest)
                    }
                    (LineKind::Unknown, v) => {
                        *self = Self::MasqueradingParagraph(
                            v,
                            mem::take(positional),
                            mem::take(named),
                            input.raw.to_string(),
                        );
                        Ok(SectionLineKind::Nest)
                    }
                    (k, _) => todo!("parse_line: SectionParser::{:?}: LineKind::{:?}", self, k),
                }
            }
            Self::MasqueradingComment(_positional, _named, _raw) => match input.kind {
                LineKind::Empty => {
                    *self = Self::Line;
                    Err("attribute lists deny?".to_string())
                }
                LineKind::CommentMarker => {
                    *self = Self::Line;
                    Ok(SectionLineKind::Comment)
                }
                LineKind::CommentDelimiter(delimiter) => {
                    *self = Self::DelimitedComment(delimiter);
                    Ok(SectionLineKind::Comment)
                }
                LineKind::OpenDelimiter(delimiter) => {
                    *self = Self::DelimitedComment(delimiter);
                    Ok(SectionLineKind::Comment)
                }
                k => todo!("parse_line: SectionParser::{:?}: LineKind::{:?}", self, k),
            },
            Self::Paragraph(l, loc) => match input.kind {
                LineKind::Empty => {
                    let p = Block::new_paragraph(l, loc.clone());
                    *self = Self::Line;
                    Ok(SectionLineKind::NestedEnd(SectionOrBlock::Block(Box::new(
                        p,
                    ))))
                }
                LineKind::CommentMarker => Ok(SectionLineKind::Skip),
                LineKind::CommentDelimiter(delimiter) => {
                    let p = Block::new_paragraph(l, loc.clone());
                    *self = Self::DelimitedComment(delimiter);
                    Ok(SectionLineKind::NestedEnd(SectionOrBlock::Block(Box::new(
                        p,
                    ))))
                }
                line_kind @ (LineKind::ExampleDelimiter(_)
                | LineKind::SidebarDelimiter(_)
                | LineKind::QuoteDelimiter(_)
                | LineKind::OpenDelimiter(_)
                | LineKind::ListingDelimiter(_)
                | LineKind::LiteralDelimiter(_)
                | LineKind::PassthroughDelimiter(_)) => {
                    let p = Block::new_paragraph(l, loc.clone());
                    *self = Self::Line;
                    Ok(SectionLineKind::EndWithNesting(
                        SectionOrBlock::Block(Box::new(p)),
                        line_kind,
                    ))
                }
                LineKind::InterruptingLine => {
                    let p = Block::new_paragraph(l, loc.clone());
                    *self = Self::Paragraph(
                        input.raw.to_string(),
                        Location::new(input.number, input.raw),
                    );
                    Ok(SectionLineKind::NestedEnd(SectionOrBlock::Block(Box::new(
                        p,
                    ))))
                }
                _ => {
                    l.push('\n');
                    l.push_str(input.raw);
                    loc.end = LocationBoundary::new(input.number, input.raw.len());
                    Ok(SectionLineKind::Nest)
                }
            },
            Self::AttributedParagraph(_positional, _named, l) => match input.kind {
                LineKind::Empty => {
                    let p = Block::new_paragraph(l, Location::new(input.number, input.raw));
                    *self = Self::Line;
                    Ok(SectionLineKind::NestedEnd(SectionOrBlock::Block(Box::new(
                        p,
                    ))))
                }
                LineKind::CommentMarker => Ok(SectionLineKind::Comment),
                LineKind::CommentDelimiter(delimiter) => {
                    let p = Block::new_paragraph(l, Location::new(input.number, input.raw));
                    *self = Self::DelimitedComment(delimiter);
                    Ok(SectionLineKind::NestedEnd(SectionOrBlock::Block(Box::new(
                        p,
                    ))))
                }
                _ => {
                    l.push('\n');
                    l.push_str(input.raw);
                    Ok(SectionLineKind::Nest)
                }
            },
            Self::MasqueradingParagraph(variant, _positional, _named, l) => match input.kind {
                LineKind::Empty => {
                    let block = variant.to_leaf(l);
                    *self = Self::Line;
                    Ok(SectionLineKind::NestedEnd(SectionOrBlock::Block(Box::new(
                        block,
                    ))))
                }
                LineKind::CommentMarker => Ok(SectionLineKind::Comment),
                LineKind::CommentDelimiter(delimiter) => {
                    let block = variant.to_leaf(l);
                    *self = Self::DelimitedComment(delimiter);
                    Ok(SectionLineKind::NestedEnd(SectionOrBlock::Block(Box::new(
                        block,
                    ))))
                }
                _ => {
                    l.push('\n');
                    l.push_str(input.raw);
                    Ok(SectionLineKind::Nest)
                }
            },
            Self::List(parser, variant, items, marker, principal, blocks) => {
                match parser.parse_line(input, empty_count)? {
                    ListLineKind::InterruptingEnd(_) => {
                        items.push(ListItem::new_with_blocks(
                            marker.to_string(),
                            principal,
                            Some(blocks.to_vec()),
                        ));
                        let list = variant.to_list(marker.to_string(), items.to_vec())?;
                        *self = Self::Line;
                        Ok(SectionLineKind::NestedEnd(SectionOrBlock::Block(Box::new(
                            list,
                        ))))
                    }
                    ListLineKind::NestedEnd(b) => {
                        blocks.push(b);
                        Ok(SectionLineKind::Nest)
                    }
                    ListLineKind::Principal(p) => {
                        principal.push_str(&p);
                        Ok(SectionLineKind::Nest)
                    }
                    ListLineKind::Marker(m, p) if m == *marker => {
                        items.push(ListItem::new_with_blocks(
                            marker.to_string(),
                            principal,
                            Some(blocks.to_vec()),
                        ));
                        *principal = p;
                        **parser = Default::default();
                        Ok(SectionLineKind::Nest)
                    }
                    ListLineKind::Marker(_, _) | ListLineKind::Nest => Ok(SectionLineKind::Nest),
                    ListLineKind::Skip => Ok(SectionLineKind::Skip),
                    ListLineKind::End(line_kind) => {
                        items.push(ListItem::new_with_blocks(
                            marker.to_string(),
                            principal,
                            Some(blocks.to_vec()),
                        ));
                        let list = variant.to_list(marker.to_string(), items.to_vec())?;
                        *self = Self::Line;
                        Ok(SectionLineKind::EndWithNesting(
                            SectionOrBlock::Block(Box::new(list)),
                            line_kind,
                        ))
                    }
                    ListLineKind::EndWithNesting(b, line_kind) => {
                        blocks.push(b);
                        items.push(ListItem::new_with_blocks(
                            marker.to_string(),
                            principal,
                            Some(blocks.to_vec()),
                        ));
                        let list = variant.to_list(marker.to_string(), items.to_vec())?;
                        *self = Self::Line;
                        Ok(SectionLineKind::EndWithNesting(
                            SectionOrBlock::Block(Box::new(list)),
                            line_kind,
                        ))
                    }
                    k => todo!(
                        "parse_line: SectionParser::{:?}: ListLineKind::{:?}",
                        self,
                        k
                    ),
                }
            }
            Self::Dlist(parser, items, marker, terms, principal, blocks) => {
                match parser.parse_line(input, empty_count)? {
                    DlistLineKind::InterruptingEnd(_) => {
                        items.push(DlistItem::new_with_blocks(
                            marker.to_string(),
                            mem::take(terms),
                            principal.clone(),
                            Some(blocks.to_vec()),
                        )?);
                        let dlist =
                            Block::new_description_list(marker.to_string(), mem::take(items))?;
                        *self = Self::Line;
                        Ok(SectionLineKind::NestedEnd(SectionOrBlock::Block(Box::new(
                            dlist,
                        ))))
                    }
                    DlistLineKind::Principal(p) => {
                        if let Some(pr) = principal {
                            pr.push('\n');
                            pr.push_str(&p);
                        } else {
                            *principal = Some(p);
                        }
                        Ok(SectionLineKind::Nest)
                    }
                    DlistLineKind::Marker(m, t, p) if m == *marker => {
                        items.push(DlistItem::new_with_blocks(
                            marker.to_string(),
                            mem::take(terms),
                            principal.clone(),
                            Some(blocks.to_vec()),
                        )?);
                        *terms = vec![t];
                        *principal = p;
                        **parser = Default::default();
                        Ok(SectionLineKind::Nest)
                    }
                    DlistLineKind::Marker(_, _, _) => Ok(SectionLineKind::Nest),
                    k => todo!(
                        "parse_line: SectionParser::{:?}: DlistLineKind::{:?}",
                        self,
                        k
                    ),
                }
            }
            Self::Section(parser, sl, title, blocks) => {
                match parser.parse_line(input, *sl, empty_count)? {
                    SectionLineKind::End(l, t) => {
                        let sec = Section::new_with_blocks(*sl, title, mem::take(blocks));
                        *self = Self::Line; // end
                        Ok(SectionLineKind::SectionEnd(Box::new(sec), l, t))
                    }
                    SectionLineKind::SectionEnd(nsec, l, t) => {
                        if *sl < l {
                            blocks.push(SectionOrBlock::Section(nsec));
                            **parser = SectionParser::Section(
                                Default::default(),
                                l,
                                t,
                                Default::default(),
                            );
                            Ok(SectionLineKind::Nest)
                        } else {
                            blocks.push(SectionOrBlock::Section(nsec));
                            let sec = Section::new_with_blocks(*sl, title, mem::take(blocks));
                            *self = Self::Line; // end
                            Ok(SectionLineKind::SectionEnd(Box::new(sec), l, t))
                        }
                    }
                    SectionLineKind::NestedEnd(body) => {
                        blocks.push(body);
                        Ok(SectionLineKind::Nest)
                    }
                    SectionLineKind::EndWithNesting(body, line_kind) => {
                        blocks.push(body);
                        Ok(SectionLineKind::Reprocess(line_kind))
                    }
                    SectionLineKind::Reprocess(line_kind) => {
                        Ok(SectionLineKind::Reprocess(line_kind))
                    }
                    SectionLineKind::Skip | SectionLineKind::Nest | SectionLineKind::Comment => {
                        Ok(SectionLineKind::Nest)
                    }
                }
            }
            Self::DelimitedComment(delimiter) => match input.kind {
                LineKind::CommentDelimiter(d) | LineKind::OpenDelimiter(d) if d == *delimiter => {
                    *self = Self::Line;
                    Ok(SectionLineKind::Comment)
                }
                _ => Ok(SectionLineKind::Comment),
            },
            Self::Delimited(parser, variant, delimiter, blocks) => {
                match parser.parse_line(input, empty_count)? {
                    ParentLineKind::Delimiter(d) if d == *delimiter => {
                        if let Some(block) = parser.finish() {
                            blocks.push(block)
                        }
                        let block = variant.to_block(delimiter.to_string(), mem::take(blocks));
                        *self = Self::Line;
                        Ok(SectionLineKind::NestedEnd(SectionOrBlock::Block(Box::new(
                            block,
                        ))))
                    }
                    ParentLineKind::NestedEnd(block) => {
                        blocks.push(*block);
                        Ok(SectionLineKind::Nest)
                    }
                    ParentLineKind::EndWithNesting(block, line_kind) => {
                        blocks.push(*block);
                        Ok(SectionLineKind::Reprocess(line_kind))
                    }
                    ParentLineKind::Reprocess(line_kind) => {
                        Ok(SectionLineKind::Reprocess(line_kind))
                    }
                    ParentLineKind::Comment
                    | ParentLineKind::Skip
                    | ParentLineKind::Delimiter(_)
                    | ParentLineKind::Nest => Ok(SectionLineKind::Nest),
                }
            }
            Self::DelimitedLeaf(variant, delimiter, lines) => match input.kind {
                LineKind::QuoteDelimiter(d)
                | LineKind::ListingDelimiter(d)
                | LineKind::LiteralDelimiter(d)
                | LineKind::PassthroughDelimiter(d)
                | LineKind::OpenDelimiter(d)
                    if d == *delimiter =>
                {
                    let block =
                        variant.to_leaf_with_delimiter(delimiter.to_string(), &lines.join("\n"));
                    *self = Self::Line;
                    Ok(SectionLineKind::NestedEnd(SectionOrBlock::Block(Box::new(
                        block,
                    ))))
                }
                _ => {
                    lines.push(input.raw.to_string());
                    Ok(SectionLineKind::Nest)
                }
            },
            Self::Break(BreakVariant::Page, loc) => match input.kind {
                LineKind::Empty => {
                    *self = Self::Line;
                    Ok(SectionLineKind::NestedEnd(SectionOrBlock::Block(Box::new(
                        Block::new_page_break(),
                    ))))
                }
                line_kind => {
                    *self = Self::Paragraph("<<<".to_string(), loc.clone());
                    Ok(SectionLineKind::Reprocess(line_kind))
                }
            },
            Self::Break(BreakVariant::Thematic, loc) => match input.kind {
                LineKind::Empty => {
                    *self = Self::Line;
                    Ok(SectionLineKind::NestedEnd(SectionOrBlock::Block(Box::new(
                        Block::new_thematic_break(),
                    ))))
                }
                line_kind => {
                    *self = Self::Paragraph("'''".to_string(), loc.clone());
                    Ok(SectionLineKind::Reprocess(line_kind))
                }
            },
        }
    }

    pub(crate) fn finish(self) -> Option<SectionOrBlock> {
        match self {
            Self::Section(parser, level, title, mut blocks) => {
                if let Some(body) = parser.finish() {
                    blocks.push(body);
                }

                Some(SectionOrBlock::Section(Box::new(Section::new_with_blocks(
                    level, &title, blocks,
                ))))
            }
            Self::Line => None,
            Self::Paragraph(line, loc) => Some(SectionOrBlock::Block(Box::new(
                Block::new_paragraph(&line, loc),
            ))),
            Self::List(parser, variant, mut items, marker, principal, mut blocks) => {
                if let Some(body) = parser.finish() {
                    blocks.push(body);
                }
                items.push(ListItem::new_with_blocks(
                    marker.to_string(),
                    &principal,
                    Some(blocks),
                ));
                variant
                    .to_list(marker.to_string(), items.to_vec())
                    .ok()
                    .map(|l| SectionOrBlock::Block(Box::new(l)))
            }
            Self::Dlist(parser, mut items, marker, terms, principal, mut blocks) => {
                if let Some(body) = parser.finish() {
                    blocks.push(body);
                }
                items.push(
                    DlistItem::new_with_blocks(
                        marker.to_string(),
                        terms.to_vec(),
                        principal,
                        Some(blocks),
                    )
                    .unwrap(),
                );
                Block::new_description_list(marker.to_string(), items)
                    .ok()
                    .map(|d| SectionOrBlock::Block(Box::new(d)))
            }
            Self::DelimitedComment(delimiter) => {
                eprintln!("WARN: unterminated: `{}`", delimiter);
                None
            }
            Self::Delimited(parser, variant, delimiter, mut blocks) => {
                eprintln!("WARN: unterminated: `{}`", delimiter);
                if let Some(block) = parser.finish() {
                    blocks.push(block)
                }
                Some(SectionOrBlock::Block(Box::new(
                    variant.to_block(delimiter, blocks),
                )))
            }
            Self::DelimitedLeaf(variant, delimiter, lines) => {
                eprintln!("WARN: unterminated: `{}`", delimiter);
                Some(SectionOrBlock::Block(Box::new(
                    variant.to_leaf_with_delimiter(delimiter, &lines.join("\n")),
                )))
            }
            _ => todo!("finish: SectionParser::{:?}", self),
        }
    }
}

#[derive(Debug)]
pub(crate) enum SectionLineKind {
    Comment,
    Skip,
    End(usize, String),
    SectionEnd(Box<Section>, usize, String),
    Nest,
    NestedEnd(SectionOrBlock),
    EndWithNesting(SectionOrBlock, LineKind),
    Reprocess(LineKind),
}

#[derive(Debug, Default)]
pub(crate) enum ParentParser {
    #[default]
    Line,
    Attributed(Box<[String]>, HashMap<String, String>, String),
    MasqueradingParent(
        ParentVariant,
        Box<[String]>,
        HashMap<String, String>,
        String,
    ),
    MasqueradingLeaf(LeafVariant, Box<[String]>, HashMap<String, String>, String),
    MasqueradingComment(Box<[String]>, HashMap<String, String>, String),
    Paragraph(String, Location),
    AttributedParagraph(Box<[String]>, HashMap<String, String>, String),
    MasqueradingParagraph(LeafVariant, Box<[String]>, HashMap<String, String>, String),
    List(
        Box<ListParser>,
        ListVariant,
        Vec<ListItem>,
        String,
        String,
        Vec<Block>,
    ),
    Dlist(
        Box<DlistParser>,
        Vec<DlistItem>,
        String,
        Vec<String>,
        Option<String>,
        Vec<Block>,
    ),
    DelimitedComment(String),
    Delimited(Box<ParentParser>, ParentVariant, String, Vec<Block>),
    DelimitedLeaf(LeafVariant, String, Vec<String>),
    Break(BreakVariant, Location),
}
impl ParentParser {
    fn parse_line(
        &mut self,
        input: LineInput,
        empty_count: usize,
    ) -> Result<ParentLineKind, String> {
        match self {
            Self::Line => match input.kind {
                LineKind::Empty => Ok(ParentLineKind::Skip),
                LineKind::CommentMarker => Ok(ParentLineKind::Comment),
                LineKind::CommentDelimiter(delimiter) => {
                    *self = Self::DelimitedComment(delimiter);
                    Ok(ParentLineKind::Comment)
                }
                LineKind::HeadingMarker { level, title } => Ok(ParentLineKind::NestedEnd(
                    Box::new(Block::Heading(DiscreteHeading::new(level, &title))),
                )),
                LineKind::AttributeLine(positional, named) => {
                    *self = match positional.first().map(String::as_str) {
                        Some("CAUTION") => Self::MasqueradingParent(
                            ParentVariant::Caution,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),
                        Some("IMPORTANT") => Self::MasqueradingParent(
                            ParentVariant::Important,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),
                        Some("NOTE") => Self::MasqueradingParent(
                            ParentVariant::Note,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),
                        Some("TIP") => Self::MasqueradingParent(
                            ParentVariant::Tip,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),
                        Some("WARNING") => Self::MasqueradingParent(
                            ParentVariant::Warning,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),
                        Some("example") => Self::MasqueradingParent(
                            ParentVariant::Example,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),
                        Some("sidebar") => Self::MasqueradingParent(
                            ParentVariant::Sidebar,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),
                        Some("quote") => Self::MasqueradingParent(
                            ParentVariant::Quote,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),
                        Some("open") => Self::MasqueradingParent(
                            ParentVariant::Open,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),

                        Some("listing") => Self::MasqueradingLeaf(
                            LeafVariant::Listing,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),
                        Some("literal") => Self::MasqueradingLeaf(
                            LeafVariant::Literal,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),
                        Some("pass") => Self::MasqueradingLeaf(
                            LeafVariant::Passthrough,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),
                        Some("source") => Self::MasqueradingLeaf(
                            LeafVariant::Source,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),
                        Some("stem") => Self::MasqueradingLeaf(
                            LeafVariant::Stem,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),
                        Some("verse") => Self::MasqueradingLeaf(
                            LeafVariant::Verse,
                            positional,
                            named,
                            input.raw.to_string(),
                        ),

                        Some("comment") => {
                            Self::MasqueradingComment(positional, named, input.raw.to_string())
                        }
                        _ => Self::Attributed(positional, named, input.raw.to_string()),
                    };
                    Ok(ParentLineKind::Nest)
                }
                LineKind::ExampleDelimiter(delimiter) => {
                    *self = Self::Delimited(
                        Default::default(),
                        ParentVariant::Example,
                        delimiter.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ParentLineKind::Delimiter(delimiter))
                }
                LineKind::SidebarDelimiter(delimiter) => {
                    *self = Self::Delimited(
                        Default::default(),
                        ParentVariant::Sidebar,
                        delimiter.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ParentLineKind::Delimiter(delimiter))
                }
                LineKind::QuoteDelimiter(delimiter) => {
                    *self = Self::Delimited(
                        Default::default(),
                        ParentVariant::Quote,
                        delimiter.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ParentLineKind::Delimiter(delimiter))
                }
                LineKind::OpenDelimiter(delimiter) => {
                    *self = Self::Delimited(
                        Default::default(),
                        ParentVariant::Open,
                        delimiter.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ParentLineKind::Delimiter(delimiter))
                }
                LineKind::ListingDelimiter(delimiter) => {
                    *self = Self::DelimitedLeaf(
                        LeafVariant::Listing,
                        delimiter.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ParentLineKind::Delimiter(delimiter))
                }
                LineKind::LiteralDelimiter(delimiter) => {
                    *self = Self::DelimitedLeaf(
                        LeafVariant::Literal,
                        delimiter.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ParentLineKind::Delimiter(delimiter))
                }
                LineKind::PassthroughDelimiter(delimiter) => {
                    *self = Self::DelimitedLeaf(
                        LeafVariant::Passthrough,
                        delimiter.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ParentLineKind::Delimiter(delimiter))
                }
                LineKind::UnorderedListMarker { marker, principal } => {
                    *self = Self::List(
                        Default::default(),
                        ListVariant::Unordered,
                        Vec::with_capacity(0),
                        marker,
                        principal,
                        Vec::with_capacity(0),
                    );
                    Ok(ParentLineKind::Nest)
                }
                LineKind::OrderedListMarker { marker, principal } => {
                    *self = Self::List(
                        Default::default(),
                        ListVariant::Ordered,
                        Vec::with_capacity(0),
                        marker,
                        principal,
                        Vec::with_capacity(0),
                    );
                    Ok(ParentLineKind::Nest)
                }
                LineKind::OffsetOrderedListMarker { offset, principal } => {
                    *self = Self::List(
                        Default::default(),
                        ListVariant::Ordered,
                        Vec::with_capacity(0),
                        format!("{}.", offset),
                        principal,
                        Vec::with_capacity(0),
                    );
                    Ok(ParentLineKind::Nest)
                }
                LineKind::CalloutListMarker { principal } => {
                    *self = Self::List(
                        Default::default(),
                        ListVariant::Ordered,
                        Vec::with_capacity(0),
                        "<.>".to_string(),
                        principal,
                        Vec::with_capacity(0),
                    );
                    Ok(ParentLineKind::Nest)
                }
                LineKind::OffsetCalloutListMarker { offset, principal } => {
                    *self = Self::List(
                        Default::default(),
                        ListVariant::Ordered,
                        Vec::with_capacity(0),
                        format!("<{}>", offset),
                        principal,
                        Vec::with_capacity(0),
                    );
                    Ok(ParentLineKind::Nest)
                }
                LineKind::DescriptionListMarker {
                    marker,
                    term,
                    principal,
                } => {
                    *self = Self::Dlist(
                        Default::default(),
                        Vec::with_capacity(0),
                        marker,
                        vec![term],
                        principal,
                        Vec::with_capacity(0),
                    );
                    Ok(ParentLineKind::Nest)
                }
                LineKind::BlockMacro(name, target, positional, named) => {
                    let block = match (name, target, positional.as_ref(), named) {
                        (n, t, _, _) if n == "image" && !t.is_empty() => Ok(Block::new_image(t)),
                        (n, t, _, _) if n == "video" && !t.is_empty() => Ok(Block::new_video(t)),
                        (n, t, _, _) if n == "audio" && !t.is_empty() => Ok(Block::new_audio(t)),
                        (n, t, [p], a)
                            if n == "toc" && t.is_empty() && p.is_empty() && a.is_empty() =>
                        {
                            Ok(Block::new_toc())
                        }
                        (n, _, _, _) if n == "toc" => Err(format!(
                            "table of contents macro not allow target and attributes: {}",
                            input.raw
                        )),
                        (n, t, _, _) => Err(format!("unsupported block macro: {}::{}[]", n, t)),
                    }?;
                    Ok(ParentLineKind::NestedEnd(Box::new(block)))
                }
                LineKind::PageBreak => {
                    if empty_count > 0 {
                        *self =
                            Self::Break(BreakVariant::Page, Location::new(input.number, input.raw));
                        Ok(ParentLineKind::Nest)
                    } else {
                        *self = Self::Paragraph(
                            input.raw.to_string(),
                            Location::new(input.number, input.raw),
                        );
                        Ok(ParentLineKind::Nest)
                    }
                }
                LineKind::ThematicBreak => {
                    if empty_count > 0 {
                        *self = Self::Break(
                            BreakVariant::Thematic,
                            Location::new(input.number, input.raw),
                        );
                        Ok(ParentLineKind::Nest)
                    } else {
                        *self = Self::Paragraph(
                            input.raw.to_string(),
                            Location::new(input.number, input.raw),
                        );
                        Ok(ParentLineKind::Nest)
                    }
                }
                LineKind::ClearDocumentAttribute(_)
                | LineKind::UnsetDocumentAttribute(_)
                | LineKind::BooleanDocumentAttribute(_)
                | LineKind::DocumentAttribute(_, _) => {
                    eprintln!("WARN: unsupported unset a document attribute in the body");
                    *self = Self::Paragraph(
                        input.raw.to_string(),
                        Location::new(input.number, input.raw),
                    );
                    Ok(ParentLineKind::Nest)
                }
                LineKind::Unknown => {
                    *self = Self::Paragraph(
                        input.raw.to_string(),
                        Location::new(input.number, input.raw),
                    );
                    Ok(ParentLineKind::Nest)
                }
                k => todo!("parse_line: ParentParser::{:?}: LineKind::{:?}", self, k),
            },
            Self::Attributed(positional, named, _raw) => match input.kind {
                LineKind::Empty => {
                    *self = Self::Line;
                    Err("attribute lists deny?".to_string())
                }
                LineKind::CommentMarker => {
                    eprintln!("WARN: attributed comment line");
                    *self = Self::Line;
                    Ok(ParentLineKind::Comment)
                }
                LineKind::CommentDelimiter(delimiter) => {
                    eprintln!("WARN: attributed comment block");
                    *self = Self::DelimitedComment(delimiter);
                    Ok(ParentLineKind::Comment)
                }
                LineKind::ExampleDelimiter(delimiter) => {
                    *self = Self::Delimited(
                        Default::default(),
                        ParentVariant::Example,
                        delimiter.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ParentLineKind::Delimiter(delimiter))
                }
                LineKind::SidebarDelimiter(delimiter) => {
                    *self = Self::Delimited(
                        Default::default(),
                        ParentVariant::Sidebar,
                        delimiter.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ParentLineKind::Delimiter(delimiter))
                }
                LineKind::QuoteDelimiter(delimiter) => {
                    *self = Self::Delimited(
                        Default::default(),
                        ParentVariant::Quote,
                        delimiter.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ParentLineKind::Delimiter(delimiter))
                }
                LineKind::OpenDelimiter(delimiter) => {
                    *self = Self::Delimited(
                        Default::default(),
                        ParentVariant::Open,
                        delimiter.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ParentLineKind::Delimiter(delimiter))
                }
                LineKind::ListingDelimiter(delimiter) => {
                    *self = Self::DelimitedLeaf(
                        LeafVariant::Listing,
                        delimiter.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ParentLineKind::Delimiter(delimiter))
                }
                LineKind::LiteralDelimiter(delimiter) => {
                    *self = Self::DelimitedLeaf(
                        LeafVariant::Literal,
                        delimiter.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ParentLineKind::Delimiter(delimiter))
                }
                LineKind::PassthroughDelimiter(delimiter) => {
                    *self = Self::DelimitedLeaf(
                        LeafVariant::Passthrough,
                        delimiter.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ParentLineKind::Delimiter(delimiter))
                }
                LineKind::Unknown => {
                    *self = Self::AttributedParagraph(
                        mem::take(positional),
                        mem::take(named),
                        input.raw.to_string(),
                    );
                    Ok(ParentLineKind::Nest)
                }
                k => todo!("parse_line: ParentParser::{:?}: LineKind::{:?}", self, k),
            },
            Self::MasqueradingParent(variant, _positional, _named, _raw) => {
                match (input.kind, *variant) {
                    (LineKind::Empty, _) => {
                        *self = Self::Line;
                        Err("attribute lists deny?".to_string())
                    }
                    (LineKind::CommentMarker, _) => {
                        eprintln!("WARN: masquerading comment line?");
                        *self = Self::Line;
                        Ok(ParentLineKind::Comment)
                    }
                    (LineKind::CommentDelimiter(delimiter), _) => {
                        eprintln!("WARN: masquerading comment block?");
                        *self = Self::DelimitedComment(delimiter);
                        Ok(ParentLineKind::Comment)
                    }
                    (
                        LineKind::ExampleDelimiter(delimiter),
                        v @ (ParentVariant::Caution
                        | ParentVariant::Important
                        | ParentVariant::Note
                        | ParentVariant::Tip
                        | ParentVariant::Warning
                        | ParentVariant::Example),
                    ) => {
                        *self = Self::Delimited(
                            Default::default(),
                            v,
                            delimiter.clone(),
                            Vec::with_capacity(0),
                        );
                        Ok(ParentLineKind::Delimiter(delimiter))
                    }
                    (LineKind::SidebarDelimiter(delimiter), ParentVariant::Sidebar) => {
                        *self = Self::Delimited(
                            Default::default(),
                            ParentVariant::Sidebar,
                            delimiter.clone(),
                            Vec::with_capacity(0),
                        );
                        Ok(ParentLineKind::Delimiter(delimiter))
                    }
                    (LineKind::QuoteDelimiter(delimiter), ParentVariant::Quote) => {
                        *self = Self::Delimited(
                            Default::default(),
                            ParentVariant::Quote,
                            delimiter.clone(),
                            Vec::with_capacity(0),
                        );
                        Ok(ParentLineKind::Delimiter(delimiter))
                    }
                    (LineKind::OpenDelimiter(delimiter), v) => {
                        *self = Self::Delimited(
                            Default::default(),
                            v,
                            delimiter.clone(),
                            Vec::with_capacity(0),
                        );
                        Ok(ParentLineKind::Delimiter(delimiter))
                    }
                    (k, _) => todo!("parse_line: ParentParser::{:?}: LineKind::{:?}", self, k),
                }
            }
            Self::MasqueradingLeaf(variant, positional, named, _raw) => {
                match (input.kind, *variant) {
                    (LineKind::Empty, _) => {
                        *self = Self::Line;
                        Err("attribute lists deny?".to_string())
                    }
                    (LineKind::CommentMarker, _) => {
                        eprintln!("WARN: masquerading comment line?");
                        *self = Self::Line;
                        Ok(ParentLineKind::Comment)
                    }
                    (LineKind::CommentDelimiter(delimiter), _) => {
                        eprintln!("WARN: masquerading comment block?");
                        *self = Self::DelimitedComment(delimiter);
                        Ok(ParentLineKind::Comment)
                    }
                    (LineKind::QuoteDelimiter(delimiter), LeafVariant::Verse) => {
                        *self = Self::DelimitedLeaf(
                            LeafVariant::Verse,
                            delimiter.clone(),
                            Vec::with_capacity(0),
                        );
                        Ok(ParentLineKind::Delimiter(delimiter))
                    }
                    (
                        LineKind::OpenDelimiter(delimiter),
                        v @ (LeafVariant::Listing
                        | LeafVariant::Source
                        | LeafVariant::Literal
                        | LeafVariant::Passthrough
                        | LeafVariant::Verse),
                    ) => {
                        *self = Self::DelimitedLeaf(v, delimiter.clone(), Vec::with_capacity(0));
                        Ok(ParentLineKind::Delimiter(delimiter))
                    }
                    (
                        LineKind::ListingDelimiter(delimiter),
                        v @ (LeafVariant::Listing | LeafVariant::Source | LeafVariant::Literal),
                    ) => {
                        *self = Self::DelimitedLeaf(v, delimiter.clone(), Vec::with_capacity(0));
                        Ok(ParentLineKind::Delimiter(delimiter))
                    }
                    (
                        LineKind::LiteralDelimiter(delimiter),
                        v @ (LeafVariant::Listing | LeafVariant::Literal),
                    ) => {
                        *self = Self::DelimitedLeaf(v, delimiter.clone(), Vec::with_capacity(0));
                        Ok(ParentLineKind::Delimiter(delimiter))
                    }
                    (
                        LineKind::PassthroughDelimiter(delimiter),
                        v @ (LeafVariant::Passthrough | LeafVariant::Stem),
                    ) => {
                        *self = Self::DelimitedLeaf(v, delimiter.clone(), Vec::with_capacity(0));
                        Ok(ParentLineKind::Delimiter(delimiter))
                    }
                    (LineKind::Unknown, v) => {
                        *self = Self::MasqueradingParagraph(
                            v,
                            mem::take(positional),
                            mem::take(named),
                            input.raw.to_string(),
                        );
                        Ok(ParentLineKind::Nest)
                    }
                    (k, _) => todo!("parse_line: ParentParser::{:?}: LineKind::{:?}", self, k),
                }
            }
            Self::MasqueradingComment(_positional, _named, _raw) => match input.kind {
                LineKind::Empty => {
                    *self = Self::Line;
                    Err("attribute lists deny?".to_string())
                }
                LineKind::CommentMarker => {
                    *self = Self::Line;
                    Ok(ParentLineKind::Comment)
                }
                LineKind::CommentDelimiter(delimiter) => {
                    *self = Self::DelimitedComment(delimiter);
                    Ok(ParentLineKind::Comment)
                }
                LineKind::OpenDelimiter(delimiter) => {
                    *self = Self::DelimitedComment(delimiter);
                    Ok(ParentLineKind::Comment)
                }
                k => todo!("parse_line: ParentParser::{:?}: LineKind::{:?}", self, k),
            },
            Self::Paragraph(l, loc) => match input.kind {
                LineKind::Empty => {
                    let p = Block::new_paragraph(l, loc.clone());
                    *self = Self::Line;
                    Ok(ParentLineKind::NestedEnd(Box::new(p)))
                }
                LineKind::CommentMarker => Ok(ParentLineKind::Comment),
                LineKind::CommentDelimiter(delimiter) => {
                    let p = Block::new_paragraph(l, loc.clone());
                    *self = Self::DelimitedComment(delimiter);
                    Ok(ParentLineKind::NestedEnd(Box::new(p)))
                }
                line_kind @ (LineKind::ExampleDelimiter(_)
                | LineKind::SidebarDelimiter(_)
                | LineKind::QuoteDelimiter(_)
                | LineKind::OpenDelimiter(_)
                | LineKind::ListingDelimiter(_)
                | LineKind::LiteralDelimiter(_)
                | LineKind::PassthroughDelimiter(_)) => {
                    let p = Block::new_paragraph(l, loc.clone());
                    *self = Self::Line;
                    Ok(ParentLineKind::EndWithNesting(Box::new(p), line_kind))
                }
                LineKind::InterruptingLine => {
                    let p = Block::new_paragraph(l, loc.clone());
                    *self = Self::Paragraph(
                        input.raw.to_string(),
                        Location::new(input.number, input.raw),
                    );
                    Ok(ParentLineKind::NestedEnd(Box::new(p)))
                }
                _ => {
                    l.push('\n');
                    l.push_str(input.raw);
                    loc.end = LocationBoundary::new(input.number, input.raw.len());
                    Ok(ParentLineKind::Nest)
                }
            },
            Self::AttributedParagraph(_positional, _named, l) => match input.kind {
                LineKind::Empty => {
                    let p = Block::new_paragraph(l, Location::new(input.number, input.raw));
                    *self = Self::Line;
                    Ok(ParentLineKind::NestedEnd(Box::new(p)))
                }
                LineKind::CommentMarker => Ok(ParentLineKind::Comment),
                LineKind::CommentDelimiter(delimiter) => {
                    let p = Block::new_paragraph(l, Location::new(input.number, input.raw));
                    *self = Self::DelimitedComment(delimiter);
                    Ok(ParentLineKind::NestedEnd(Box::new(p)))
                }
                _ => {
                    l.push('\n');
                    l.push_str(input.raw);
                    Ok(ParentLineKind::Nest)
                }
            },
            Self::MasqueradingParagraph(variant, _positional, _named, l) => match input.kind {
                LineKind::Empty => {
                    let block = variant.to_leaf(l);
                    *self = Self::Line;
                    Ok(ParentLineKind::NestedEnd(Box::new(block)))
                }
                LineKind::CommentMarker => Ok(ParentLineKind::Comment),
                LineKind::CommentDelimiter(delimiter) => {
                    let block = variant.to_leaf(l);
                    *self = Self::DelimitedComment(delimiter);
                    Ok(ParentLineKind::NestedEnd(Box::new(block)))
                }
                _ => {
                    l.push('\n');
                    l.push_str(input.raw);
                    Ok(ParentLineKind::Nest)
                }
            },
            Self::List(parser, variant, items, marker, principal, blocks) => {
                match parser.parse_line(input, empty_count)? {
                    ListLineKind::InterruptingEnd(_) => {
                        items.push(ListItem::new_with_blocks(
                            marker.to_string(),
                            principal,
                            Some(blocks.to_vec()),
                        ));
                        let list = variant.to_list(marker.to_string(), items.to_vec())?;
                        *self = Self::Line;
                        Ok(ParentLineKind::NestedEnd(Box::new(list)))
                    }
                    ListLineKind::Principal(p) => {
                        principal.push_str(&p);
                        Ok(ParentLineKind::Nest)
                    }
                    ListLineKind::Marker(m, p) if m == *marker => {
                        items.push(ListItem::new_with_blocks(
                            marker.to_string(),
                            principal,
                            Some(blocks.to_vec()),
                        ));
                        *principal = p;
                        **parser = Default::default();
                        Ok(ParentLineKind::Nest)
                    }
                    ListLineKind::Skip => Ok(ParentLineKind::Skip),
                    ListLineKind::Marker(_, _) => Ok(ParentLineKind::Nest),
                    ListLineKind::Delimiter(delimiter) => Ok(ParentLineKind::Delimiter(delimiter)),
                    ListLineKind::End(line_kind) => {
                        items.push(ListItem::new_with_blocks(
                            marker.to_string(),
                            principal,
                            Some(blocks.to_vec()),
                        ));
                        let list = variant.to_list(marker.to_string(), items.to_vec())?;
                        *self = Self::Line;
                        Ok(ParentLineKind::EndWithNesting(Box::new(list), line_kind))
                    }
                    ListLineKind::EndWithNesting(child, line_kind) => {
                        blocks.push(child);
                        items.push(ListItem::new_with_blocks(
                            marker.to_string(),
                            principal,
                            Some(blocks.to_vec()),
                        ));
                        let list = variant.to_list(marker.to_string(), items.to_vec())?;
                        *self = Self::Line;
                        Ok(ParentLineKind::EndWithNesting(Box::new(list), line_kind))
                    }
                    k => todo!(
                        "parse_line: ParentParser::{:?}: ListLineKind::{:?}",
                        self,
                        k
                    ),
                }
            }
            Self::DelimitedComment(delimiter) => match input.kind {
                LineKind::CommentDelimiter(d) | LineKind::OpenDelimiter(d) if d == *delimiter => {
                    *self = Self::Line;
                    Ok(ParentLineKind::Comment)
                }
                _ => Ok(ParentLineKind::Comment),
            },
            Self::Delimited(parser, variant, delimiter, blocks) => {
                match parser.parse_line(input, empty_count)? {
                    ParentLineKind::Delimiter(d) if d == *delimiter => {
                        if let Some(block) = parser.finish() {
                            blocks.push(block)
                        }
                        let block = variant.to_block(delimiter.to_string(), mem::take(blocks));
                        *self = Self::Line;
                        Ok(ParentLineKind::NestedEnd(Box::new(block)))
                    }
                    ParentLineKind::NestedEnd(block) => {
                        blocks.push(*block);
                        Ok(ParentLineKind::Nest)
                    }
                    ParentLineKind::EndWithNesting(block, line_kind) => {
                        blocks.push(*block);
                        Ok(ParentLineKind::Reprocess(line_kind))
                    }
                    ParentLineKind::Reprocess(line_kind) => {
                        Ok(ParentLineKind::Reprocess(line_kind))
                    }
                    ParentLineKind::Comment
                    | ParentLineKind::Skip
                    | ParentLineKind::Delimiter(_)
                    | ParentLineKind::Nest => Ok(ParentLineKind::Nest),
                }
            }
            Self::DelimitedLeaf(variant, delimiter, lines) => match input.kind {
                LineKind::QuoteDelimiter(d)
                | LineKind::ListingDelimiter(d)
                | LineKind::LiteralDelimiter(d)
                | LineKind::PassthroughDelimiter(d)
                | LineKind::OpenDelimiter(d)
                    if d == *delimiter =>
                {
                    let block =
                        variant.to_leaf_with_delimiter(delimiter.to_string(), &lines.join("\n"));
                    *self = Self::Line;
                    Ok(ParentLineKind::NestedEnd(Box::new(block)))
                }
                _ => {
                    lines.push(input.raw.to_string());
                    Ok(ParentLineKind::Nest)
                }
            },
            Self::Break(BreakVariant::Page, loc) => match input.kind {
                LineKind::Empty => {
                    *self = Self::Line;
                    Ok(ParentLineKind::NestedEnd(Box::new(Block::new_page_break())))
                }
                line_kind => {
                    *self = Self::Paragraph("<<<".to_string(), loc.clone());
                    Ok(ParentLineKind::Reprocess(line_kind))
                }
            },
            Self::Break(BreakVariant::Thematic, loc) => match input.kind {
                LineKind::Empty => {
                    *self = Self::Line;
                    Ok(ParentLineKind::NestedEnd(Box::new(
                        Block::new_thematic_break(),
                    )))
                }
                line_kind => {
                    *self = Self::Paragraph("'''".to_string(), loc.clone());
                    Ok(ParentLineKind::Reprocess(line_kind))
                }
            },
            _ => todo!("parse_line: ParentParser::{:?}", self),
        }
    }

    fn finish(&self) -> Option<Block> {
        match self {
            Self::Line => None,
            Self::List(parser, variant, items, marker, principal, blocks) => {
                let mut items = items.to_vec();
                let mut blocks = blocks.to_vec();
                if let Some(body) = parser.finish() {
                    blocks.push(body);
                }
                items.push(ListItem::new_with_blocks(
                    marker.to_string(),
                    principal,
                    Some(blocks),
                ));
                variant.to_list(marker.to_string(), items).ok()
            }
            Self::Dlist(parser, items, marker, terms, principal, blocks) => {
                let mut items = items.to_vec();
                let mut blocks = blocks.to_vec();
                if let Some(body) = parser.finish() {
                    blocks.push(body);
                }
                items.push(
                    DlistItem::new_with_blocks(
                        marker.to_string(),
                        terms.to_vec(),
                        principal.clone(),
                        Some(blocks),
                    )
                    .unwrap(),
                );
                Block::new_description_list(marker.to_string(), items).ok()
            }
            Self::DelimitedComment(delimiter) => {
                eprintln!("WARN: unterminated: `{}`", delimiter);
                None
            }
            Self::Delimited(parser, variant, delimiter, blocks) => {
                let mut blocks = blocks.to_vec();
                if let Some(block) = parser.finish() {
                    blocks.push(block)
                }
                if blocks.is_empty() {
                    None
                } else {
                    eprintln!("WARN: unterminated: `{}`", delimiter);
                    Some(variant.to_block(delimiter.to_string(), blocks))
                }
            }
            Self::DelimitedLeaf(variant, delimiter, lines) => {
                eprintln!("WARN: unterminated: `{}`", delimiter);
                Some(variant.to_leaf_with_delimiter(delimiter.to_string(), &lines.join("\n")))
            }
            _ => todo!("finish: ParentParser::{:?}", self),
        }
    }
}

#[derive(Debug)]
pub(crate) enum ParentLineKind {
    Comment,
    Skip,
    Delimiter(String),
    Nest,
    NestedEnd(Box<Block>),
    EndWithNesting(Box<Block>, LineKind),
    Reprocess(LineKind),
}

#[derive(Debug, Default)]
pub(crate) enum ListParser {
    #[default]
    Principal,
    Line,
    ListContinuation(Location),
    ContinuedParagraph(String, Location),
    Child(
        Box<ListParser>,
        ListVariant,
        Vec<ListItem>,
        String,
        String,
        Vec<Block>,
    ),
    Delimited(Box<ParentParser>, ParentVariant, String, Vec<Block>),
    DelimitedLeaf(LeafVariant, String, Vec<String>),
}
impl ListParser {
    fn parse_line(&mut self, input: LineInput, empty_count: usize) -> Result<ListLineKind, String> {
        match self {
            Self::Principal => match input.kind {
                LineKind::Empty => {
                    *self = Self::Line;
                    Ok(ListLineKind::Skip)
                }
                LineKind::InterruptingLine => {
                    *self = Self::ListContinuation(Location::new(input.number, input.raw));
                    Ok(ListLineKind::Nest)
                }
                LineKind::UnorderedListMarker { marker, principal } => {
                    *self = Self::Child(
                        Default::default(),
                        ListVariant::Unordered,
                        Vec::with_capacity(0),
                        marker.clone(),
                        principal.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ListLineKind::Marker(marker, principal))
                }
                LineKind::OrderedListMarker { marker, principal } => {
                    *self = Self::Child(
                        Default::default(),
                        ListVariant::Ordered,
                        Vec::with_capacity(0),
                        marker.clone(),
                        principal.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ListLineKind::Marker(marker, principal))
                }
                LineKind::OffsetOrderedListMarker { offset, principal } => {
                    *self = Self::Child(
                        Default::default(),
                        ListVariant::Ordered,
                        Vec::with_capacity(0),
                        format!("{}.", offset),
                        principal.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ListLineKind::OffsetOrderedMarker(offset, principal))
                }
                LineKind::CalloutListMarker { principal } => {
                    let marker = "<.>".to_string();
                    *self = Self::Child(
                        Default::default(),
                        ListVariant::Callout,
                        Vec::with_capacity(0),
                        marker.clone(),
                        principal.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ListLineKind::Marker(marker, principal))
                }
                LineKind::OffsetCalloutListMarker { offset, principal } => {
                    *self = Self::Child(
                        Default::default(),
                        ListVariant::Callout,
                        Vec::with_capacity(0),
                        format!("<{}>", offset),
                        principal.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ListLineKind::OffsetCalloutMarker(offset, principal))
                }
                LineKind::Unknown if empty_count == 0 => {
                    Ok(ListLineKind::Principal(input.raw.to_string()))
                }
                line_kind => Ok(ListLineKind::End(line_kind)),
            },
            Self::Line => match input.kind {
                // TODO: Separating Lists, Compound List Items and list continuation
                LineKind::Empty => Ok(ListLineKind::Skip),
                LineKind::InterruptingLine => Ok(ListLineKind::InterruptingEnd(empty_count - 1)),
                LineKind::CommentMarker => todo!(
                    "separating lists: require surrounded by empty lines. currently not keep state"
                ),
                LineKind::UnorderedListMarker { marker, principal } => {
                    *self = Self::Child(
                        Default::default(),
                        ListVariant::Unordered,
                        Vec::with_capacity(0),
                        marker.clone(),
                        principal.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ListLineKind::Marker(marker, principal))
                }
                LineKind::OrderedListMarker { marker, principal } => {
                    *self = Self::Child(
                        Default::default(),
                        ListVariant::Ordered,
                        Vec::with_capacity(0),
                        marker.clone(),
                        principal.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ListLineKind::Marker(marker, principal))
                }
                LineKind::OffsetOrderedListMarker { offset, principal } => {
                    *self = Self::Child(
                        Default::default(),
                        ListVariant::Ordered,
                        Vec::with_capacity(0),
                        format!("{}.", offset),
                        principal.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ListLineKind::OffsetOrderedMarker(offset, principal))
                }
                LineKind::CalloutListMarker { principal } => {
                    let marker = "<.>".to_string();
                    *self = Self::Child(
                        Default::default(),
                        ListVariant::Callout,
                        Vec::with_capacity(0),
                        marker.clone(),
                        principal.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ListLineKind::Marker(marker, principal))
                }
                LineKind::OffsetCalloutListMarker { offset, principal } => {
                    *self = Self::Child(
                        Default::default(),
                        ListVariant::Callout,
                        Vec::with_capacity(0),
                        format!("<{}>", offset),
                        principal.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ListLineKind::OffsetCalloutMarker(offset, principal))
                }
                line_kind => Ok(ListLineKind::End(line_kind)),
            },
            Self::ListContinuation(_) => match input.kind {
                LineKind::ExampleDelimiter(delimiter) => {
                    *self = Self::Delimited(
                        Default::default(),
                        ParentVariant::Example,
                        delimiter.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ListLineKind::Delimiter(delimiter))
                }
                LineKind::SidebarDelimiter(delimiter) => {
                    *self = Self::Delimited(
                        Default::default(),
                        ParentVariant::Sidebar,
                        delimiter.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ListLineKind::Delimiter(delimiter))
                }
                LineKind::QuoteDelimiter(delimiter) => {
                    *self = Self::Delimited(
                        Default::default(),
                        ParentVariant::Quote,
                        delimiter.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ListLineKind::Delimiter(delimiter))
                }
                LineKind::OpenDelimiter(delimiter) => {
                    *self = Self::Delimited(
                        Default::default(),
                        ParentVariant::Open,
                        delimiter.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ListLineKind::Delimiter(delimiter))
                }
                LineKind::ListingDelimiter(delimiter) => {
                    *self = Self::DelimitedLeaf(
                        LeafVariant::Listing,
                        delimiter.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ListLineKind::Delimiter(delimiter))
                }
                LineKind::LiteralDelimiter(delimiter) => {
                    *self = Self::DelimitedLeaf(
                        LeafVariant::Literal,
                        delimiter.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ListLineKind::Delimiter(delimiter))
                }
                LineKind::PassthroughDelimiter(delimiter) => {
                    *self = Self::DelimitedLeaf(
                        LeafVariant::Passthrough,
                        delimiter.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(ListLineKind::Delimiter(delimiter))
                }
                LineKind::Unknown => {
                    *self = Self::ContinuedParagraph(
                        input.raw.to_string(),
                        Location::new(input.number, input.raw),
                    );
                    Ok(ListLineKind::Skip)
                }
                k => todo!("parse_line: ListParser::{:?}: LineKind::{:?}", self, k),
            },
            Self::ContinuedParagraph(paragraph, loc) => match input.kind {
                LineKind::Unknown => {
                    paragraph.push_str(input.raw);
                    loc.end = LocationBoundary::new(input.number, input.raw.len());
                    Ok(ListLineKind::Skip)
                }
                line_kind => Ok(ListLineKind::End(line_kind)),
            },
            Self::Child(parser, variant, items, marker, principal, blocks) => {
                let loc = Location::new(input.number, input.raw);
                match parser.parse_line(input, empty_count)? {
                    ListLineKind::InterruptingEnd(count) => {
                        items.push(ListItem::new_with_blocks(
                            marker.to_string(),
                            principal,
                            Some(blocks.to_vec()),
                        ));
                        let list = variant.to_list(marker.to_string(), items.to_vec())?;
                        *self = Self::ListContinuation(loc);
                        if count == 0 {
                            Ok(ListLineKind::NestedEnd(list))
                        } else {
                            Ok(ListLineKind::ContinuationEnd(count - 1, list))
                        }
                    }
                    ListLineKind::ContinuationEnd(count, child) => {
                        blocks.push(child);
                        items.push(ListItem::new_with_blocks(
                            marker.to_string(),
                            principal,
                            Some(blocks.to_vec()),
                        ));
                        let list = variant.to_list(marker.to_string(), items.to_vec())?;
                        *self = Self::ListContinuation(loc);
                        if count == 0 {
                            Ok(ListLineKind::NestedEnd(list))
                        } else {
                            Ok(ListLineKind::ContinuationEnd(count - 1, list))
                        }
                    }
                    ListLineKind::Principal(p) => {
                        principal.push_str(&p);
                        Ok(ListLineKind::Nest)
                    }
                    ListLineKind::Marker(m, p) if m == *marker => {
                        items.push(ListItem::new_with_blocks(
                            marker.to_string(),
                            principal,
                            Some(blocks.to_vec()),
                        ));
                        *principal = p;
                        Ok(ListLineKind::Nest)
                    }
                    ListLineKind::Marker(m, p) => Ok(ListLineKind::Marker(m, p)),
                    ListLineKind::OffsetOrderedMarker(offset, p)
                        if marker.contains(|c| c != '.')
                            && matches!(variant, ListVariant::Ordered) =>
                    {
                        items.push(ListItem::new_with_blocks(
                            marker.to_string(),
                            principal,
                            Some(blocks.to_vec()),
                        ));
                        *marker = format!("{}.", offset);
                        *principal = p;
                        Ok(ListLineKind::Nest)
                    }
                    ListLineKind::OffsetOrderedMarker(offset, p) => {
                        Ok(ListLineKind::OffsetOrderedMarker(offset, p))
                    }
                    ListLineKind::OffsetCalloutMarker(offset, p)
                        if marker != "<.>" && matches!(variant, ListVariant::Callout) =>
                    {
                        items.push(ListItem::new_with_blocks(
                            marker.to_string(),
                            principal,
                            Some(blocks.to_vec()),
                        ));
                        *marker = format!("<{}>", offset);
                        *principal = p;
                        Ok(ListLineKind::Nest)
                    }
                    ListLineKind::OffsetCalloutMarker(offset, p) => {
                        Ok(ListLineKind::OffsetCalloutMarker(offset, p))
                    }
                    ListLineKind::NestedEnd(child) => {
                        blocks.push(child);
                        items.push(ListItem::new_with_blocks(
                            marker.to_string(),
                            principal,
                            Some(blocks.to_vec()),
                        ));
                        *self = Self::Line;
                        Ok(ListLineKind::Nest)
                    }
                    ListLineKind::Skip => Ok(ListLineKind::Skip),
                    ListLineKind::End(line_kind) => {
                        items.push(ListItem::new_with_blocks(
                            marker.to_string(),
                            principal,
                            Some(blocks.to_vec()),
                        ));
                        let list = variant.to_list(marker.to_string(), items.to_vec())?;
                        *self = Self::Line;
                        Ok(ListLineKind::EndWithNesting(list, line_kind))
                    }
                    ListLineKind::EndWithNesting(child, line_kind) => {
                        blocks.push(child);
                        items.push(ListItem::new_with_blocks(
                            marker.to_string(),
                            principal,
                            Some(blocks.to_vec()),
                        ));
                        let list = variant.to_list(marker.to_string(), items.to_vec())?;
                        *self = Self::Line;
                        Ok(ListLineKind::EndWithNesting(list, line_kind))
                    }
                    k => todo!("parse_line: ListParser::{:?}: ListLineKind::{:?}", self, k),
                }
            }
            _ => todo!("parse_line: ListParser::{:?}", self),
        }
    }

    fn finish(&self) -> Option<Block> {
        match self {
            Self::Principal | Self::Line => None,
            Self::ListContinuation(loc) => Some(Block::new_paragraph("+", loc.clone())),
            Self::ContinuedParagraph(p, loc) => Some(Block::new_paragraph(p, loc.clone())),
            Self::Child(parser, variant, items, marker, principal, blocks) => {
                let mut items = items.to_vec();
                let mut blocks = blocks.to_vec();
                if let Some(child) = parser.finish() {
                    blocks.push(child);
                }
                items.push(ListItem::new_with_blocks(
                    marker.to_string(),
                    principal,
                    Some(blocks),
                ));
                variant.to_list(marker.to_string(), items).ok()
            }
            Self::Delimited(parser, variant, delimiter, blocks) => {
                let mut blocks = blocks.to_vec();
                if let Some(block) = parser.finish() {
                    blocks.push(block)
                }
                if blocks.is_empty() {
                    None
                } else {
                    eprintln!("WARN: unterminated: `{}`", delimiter);
                    Some(variant.to_block(delimiter.to_string(), blocks))
                }
            }
            Self::DelimitedLeaf(variant, delimiter, lines) => {
                eprintln!("WARN: unterminated: `{}`", delimiter);
                Some(variant.to_leaf_with_delimiter(delimiter.to_string(), &lines.join("\n")))
            }
        }
    }
}

#[derive(Debug)]
pub(crate) enum ListLineKind {
    Skip,
    InterruptingEnd(usize),
    ContinuationEnd(usize, Block),
    Principal(String),
    Marker(String, String),
    OffsetOrderedMarker(usize, String),
    OffsetCalloutMarker(usize, String),
    Delimiter(String),
    Nest,
    NestedEnd(Block),
    End(LineKind),
    EndWithNesting(Block, LineKind),
}

#[derive(Debug, Default)]
pub(crate) enum DlistParser {
    #[default]
    Principal,
    Line,
    ListContinuation(Location),
    ContinuedParagraph(String, Location),
    Child(
        Box<DlistParser>,
        Vec<DlistItem>,
        String,
        Vec<String>,
        Option<String>,
        Vec<Block>,
    ),
    Delimited(Box<ParentParser>, ParentVariant, String, Vec<Block>),
    DelimitedLeaf(LeafVariant, String, Vec<String>),
}
impl DlistParser {
    fn parse_line(
        &mut self,
        input: LineInput,
        empty_count: usize,
    ) -> Result<DlistLineKind, String> {
        match self {
            Self::Principal => match input.kind {
                LineKind::Empty => {
                    *self = Self::Line;
                    Ok(DlistLineKind::Skip)
                }
                LineKind::InterruptingLine => {
                    *self = Self::ListContinuation(Location::new(input.number, input.raw));
                    Ok(DlistLineKind::Nest)
                }
                LineKind::DescriptionListMarker {
                    marker,
                    term,
                    principal,
                } => {
                    *self = Self::Child(
                        Default::default(),
                        Vec::with_capacity(0),
                        marker.clone(),
                        vec![term.clone()],
                        principal.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(DlistLineKind::Marker(marker, term, principal))
                }
                LineKind::Unknown if empty_count == 0 => {
                    Ok(DlistLineKind::Principal(input.raw.to_string()))
                }
                k => todo!("parse_line: DlistParser::{:?}: LineKind::{:?}", self, k),
            },
            Self::Line => match input.kind {
                // TODO: Separating Lists, Compound List Items and list continuation
                LineKind::InterruptingLine => Ok(DlistLineKind::InterruptingEnd(empty_count - 1)),
                LineKind::CommentMarker => todo!(
                    "separating lists: require surrounded by empty lines. currently not keep state"
                ),
                k => todo!("parse_line: DlistParser::{:?}: LineKind::{:?}", self, k),
            },
            Self::ListContinuation(_) => match input.kind {
                LineKind::Unknown => {
                    *self = Self::ContinuedParagraph(
                        input.raw.to_string(),
                        Location::new(input.number, input.raw),
                    );
                    Ok(DlistLineKind::Nest)
                }
                LineKind::ExampleDelimiter(delimiter) => {
                    *self = Self::Delimited(
                        Default::default(),
                        ParentVariant::Example,
                        delimiter.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(DlistLineKind::Delimiter(delimiter))
                }
                LineKind::SidebarDelimiter(delimiter) => {
                    *self = Self::Delimited(
                        Default::default(),
                        ParentVariant::Sidebar,
                        delimiter.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(DlistLineKind::Delimiter(delimiter))
                }
                LineKind::QuoteDelimiter(delimiter) => {
                    *self = Self::Delimited(
                        Default::default(),
                        ParentVariant::Quote,
                        delimiter.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(DlistLineKind::Delimiter(delimiter))
                }
                LineKind::OpenDelimiter(delimiter) => {
                    *self = Self::Delimited(
                        Default::default(),
                        ParentVariant::Open,
                        delimiter.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(DlistLineKind::Delimiter(delimiter))
                }
                LineKind::ListingDelimiter(delimiter) => {
                    *self = Self::DelimitedLeaf(
                        LeafVariant::Listing,
                        delimiter.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(DlistLineKind::Delimiter(delimiter))
                }
                LineKind::LiteralDelimiter(delimiter) => {
                    *self = Self::DelimitedLeaf(
                        LeafVariant::Literal,
                        delimiter.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(DlistLineKind::Delimiter(delimiter))
                }
                LineKind::PassthroughDelimiter(delimiter) => {
                    *self = Self::DelimitedLeaf(
                        LeafVariant::Passthrough,
                        delimiter.clone(),
                        Vec::with_capacity(0),
                    );
                    Ok(DlistLineKind::Delimiter(delimiter))
                }
                k => todo!("parse_line: DlistParser::{:?}: LineKind::{:?}", self, k),
            },
            Self::ContinuedParagraph(paragraph, loc) => match input.kind {
                LineKind::Unknown => {
                    paragraph.push_str(input.raw);
                    loc.end = LocationBoundary::new(input.number, input.raw.len());
                    Ok(DlistLineKind::Skip)
                }
                k => todo!("parse_line: DlistParser::{:?}: LineKind::{:?}", self, k),
            },
            Self::Child(parser, items, marker, terms, principal, blocks) => {
                let loc = Location::new(input.number, input.raw);
                match parser.parse_line(input, empty_count)? {
                    DlistLineKind::InterruptingEnd(count) => {
                        items.push(DlistItem::new_with_blocks(
                            marker.to_string(),
                            mem::take(terms),
                            principal.clone(),
                            Some(blocks.to_vec()),
                        )?);
                        let dlist =
                            Block::new_description_list(marker.to_string(), mem::take(items))?;
                        *self = Self::ListContinuation(loc);
                        if count == 0 {
                            Ok(DlistLineKind::NestedEnd(dlist))
                        } else {
                            Ok(DlistLineKind::ContinuationEnd(count - 1, dlist))
                        }
                    }
                    DlistLineKind::ContinuationEnd(count, child) => {
                        blocks.push(child);
                        items.push(DlistItem::new_with_blocks(
                            marker.to_string(),
                            mem::take(terms),
                            principal.clone(),
                            Some(blocks.to_vec()),
                        )?);
                        let dlist =
                            Block::new_description_list(marker.to_string(), mem::take(items))?;
                        *self = Self::ListContinuation(loc);
                        if count == 0 {
                            Ok(DlistLineKind::NestedEnd(dlist))
                        } else {
                            Ok(DlistLineKind::ContinuationEnd(count - 1, dlist))
                        }
                    }
                    DlistLineKind::Principal(p) => {
                        if let Some(pr) = principal {
                            pr.push('\n');
                            pr.push_str(&p);
                        } else {
                            *principal = Some(p);
                        }
                        Ok(DlistLineKind::Nest)
                    }
                    DlistLineKind::Marker(m, t, p) if m == *marker => {
                        items.push(DlistItem::new_with_blocks(
                            marker.to_string(),
                            mem::take(terms),
                            principal.clone(),
                            Some(blocks.to_vec()),
                        )?);
                        *terms = vec![t];
                        *principal = p;
                        Ok(DlistLineKind::Nest)
                    }
                    DlistLineKind::Marker(m, t, p) => Ok(DlistLineKind::Marker(m, t, p)),
                    DlistLineKind::NestedEnd(child) => {
                        blocks.push(child);
                        items.push(DlistItem::new_with_blocks(
                            marker.to_string(),
                            mem::take(terms),
                            principal.clone(),
                            Some(blocks.to_vec()),
                        )?);
                        *self = Self::Line;
                        Ok(DlistLineKind::Nest)
                    }
                    DlistLineKind::Skip => Ok(DlistLineKind::Skip),
                    DlistLineKind::Delimiter(d) => Ok(DlistLineKind::Delimiter(d)),
                    k => todo!(
                        "parse_line: DlistParser::{:?}: DlistLineKind::{:?}",
                        self,
                        k
                    ),
                }
            }
            _ => todo!("parse_line: DlistParser::{:?}", self),
        }
    }

    fn finish(&self) -> Option<Block> {
        match self {
            Self::Principal | Self::Line => None,
            Self::ListContinuation(loc) => Some(Block::new_paragraph("+", loc.clone())),
            Self::ContinuedParagraph(p, loc) => Some(Block::new_paragraph(p, loc.clone())),
            Self::Child(parser, items, marker, terms, principal, blocks) => {
                let mut items = items.to_vec();
                let mut blocks = blocks.to_vec();
                if let Some(child) = parser.finish() {
                    blocks.push(child);
                }
                items.push(
                    DlistItem::new_with_blocks(
                        marker.to_string(),
                        terms.to_vec(),
                        principal.clone(),
                        Some(blocks),
                    )
                    .unwrap(),
                );
                Block::new_description_list(marker.to_string(), items).ok()
            }
            Self::Delimited(parser, variant, delimiter, blocks) => {
                let mut blocks = blocks.to_vec();
                if let Some(block) = parser.finish() {
                    blocks.push(block)
                }
                if blocks.is_empty() {
                    None
                } else {
                    eprintln!("WARN: unterminated: `{}`", delimiter);
                    Some(variant.to_block(delimiter.to_string(), blocks))
                }
            }
            Self::DelimitedLeaf(variant, delimiter, lines) => {
                eprintln!("WARN: unterminated: `{}`", delimiter);
                Some(variant.to_leaf_with_delimiter(delimiter.to_string(), &lines.join("\n")))
            }
        }
    }
}

#[derive(Debug)]
pub(crate) enum DlistLineKind {
    Skip,
    InterruptingEnd(usize),
    ContinuationEnd(usize, Block),
    Principal(String),
    Marker(String, String, Option<String>),
    Delimiter(String),
    Nest,
    NestedEnd(Block),
}

#[derive(Debug)]
pub(crate) enum ListVariant {
    Callout,
    Ordered,
    Unordered,
}
impl ListVariant {
    fn to_list(&self, marker: String, items: Vec<ListItem>) -> Result<Block, String> {
        match self {
            Self::Callout => Block::new_callout_list(marker, items),
            Self::Ordered => Block::new_ordered_list(marker, items),
            Self::Unordered => Block::new_unordered_list(marker, items),
        }
    }
}

#[derive(Debug, Copy, Clone)]
pub(crate) enum ParentVariant {
    Caution,
    Important,
    Note,
    Tip,
    Warning,
    Example,
    Sidebar,
    Quote,
    Open,
}
impl ParentVariant {
    fn to_block(self, delimiter: String, blocks: Vec<Block>) -> Block {
        match self {
            Self::Caution => Block::new_caution(delimiter, NonSectionBlockBody(blocks)),
            Self::Important => Block::new_important(delimiter, NonSectionBlockBody(blocks)),
            Self::Note => Block::new_note(delimiter, NonSectionBlockBody(blocks)),
            Self::Tip => Block::new_tip(delimiter, NonSectionBlockBody(blocks)),
            Self::Warning => Block::new_warning(delimiter, NonSectionBlockBody(blocks)),
            Self::Example => Block::new_example(delimiter, NonSectionBlockBody(blocks)),
            Self::Sidebar => Block::new_sidebar(delimiter, NonSectionBlockBody(blocks)),
            Self::Quote => Block::new_quote(delimiter, NonSectionBlockBody(blocks)),
            Self::Open => Block::new_open(delimiter, NonSectionBlockBody(blocks)),
        }
    }
}

#[derive(Debug, Copy, Clone)]
pub(crate) enum LeafVariant {
    Listing,
    Literal,
    Passthrough,
    Source,
    Stem,
    Verse,
}
impl LeafVariant {
    fn to_leaf(self, value: &str) -> Block {
        match self {
            Self::Listing => Block::new_listing(value),
            Self::Literal => Block::new_literal(value),
            Self::Passthrough => Block::new_pass(value),
            Self::Source => todo!(),
            Self::Stem => Block::new_stem(value),
            Self::Verse => Block::new_verse(value),
        }
    }

    fn to_leaf_with_delimiter(self, delimiter: String, value: &str) -> Block {
        match self {
            Self::Listing => Block::new_delimited_listing(delimiter, value),
            Self::Literal => Block::new_delimited_literal(delimiter, value),
            Self::Passthrough => Block::new_delimited_pass(delimiter, value),
            Self::Source => todo!(),
            Self::Stem => Block::new_delimited_stem(delimiter, value),
            Self::Verse => Block::new_delimited_verse(delimiter, value),
        }
    }
}

#[derive(Debug)]
pub(crate) enum BreakVariant {
    Page,
    Thematic,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;

    mod header_parser {
        use super::*;
        use std::num::NonZero;

        #[test]
        fn line_prase_line_empty() {
            let mut p = HeaderParser::Line;
            let raw = "";
            assert_matches!(
                p.parse_line(LineInput {
                    raw,
                    kind: LineKind::parse(raw),
                    number: NonZero::new(1).unwrap()
                }),
                Ok(HeaderLineKind::End)
            );
            assert_matches!(p, HeaderParser::Line);
        }

        #[test]
        fn line_prase_line_title() {
            let mut p = HeaderParser::Line;
            let raw = "= The Intrepid Chronicles";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(1).unwrap() }),
                Ok(HeaderLineKind::Title(t1, LineKind::HeadingMarker { level: 0, title: t2 })) if t1 == "The Intrepid Chronicles" && t1 == t2
            );
            assert_matches!(p, HeaderParser::AuthorLine);
        }

        #[test]
        fn line_prase_line_attribute() {
            let mut p = HeaderParser::Line;
            let raw = ":name-of-an-attribute: value of the attribute";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(1).unwrap() }),
                Ok(HeaderLineKind::Attribute(n, v))
                    if n == "name-of-an-attribute"
                    && v == "value of the attribute"
            );
            assert_matches!(p, HeaderParser::Line);
        }

        #[test]
        fn line_prase_line_preferred_unset_attribute() {
            let mut p = HeaderParser::Line;
            let raw = ":!name:";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(1).unwrap() }),
                Ok(HeaderLineKind::UnsetAttribute(n)) if n == "name"
            );
            assert_matches!(p, HeaderParser::Line);
        }

        #[test]
        fn line_prase_line_unset_attribute() {
            let mut p = HeaderParser::Line;
            let raw = ":name!:";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(1).unwrap() }),
                Ok(HeaderLineKind::UnsetAttribute(n)) if n == "name"
            );
            assert_matches!(p, HeaderParser::Line);
        }

        #[test]
        fn line_prase_line_clear_attribute() {
            let mut p = HeaderParser::Line;
            let raw = ":!name!:";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(1).unwrap() }),
                Ok(HeaderLineKind::ClearAttribute(n)) if n == "name"
            );
            assert_matches!(p, HeaderParser::Line);
        }

        #[test]
        fn line_prase_line_boolean_attribute() {
            let mut p = HeaderParser::Line;
            let raw = ":name-of-an-attribute:";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(1).unwrap() }),
                Ok(HeaderLineKind::Attribute(n, v))
                    if n == "name-of-an-attribute"
                    && v.is_empty()
            );
            assert_matches!(p, HeaderParser::Line);
        }

        #[test]
        fn line_prase_line_wrap_attribute() {
            let mut p = HeaderParser::Line;
            let raw = ":description: If you have a very long line of text \\";
            assert_matches!(
                p.parse_line(LineInput {
                    raw,
                    kind: LineKind::parse(raw),
                    number: NonZero::new(1).unwrap()
                }),
                Ok(HeaderLineKind::Wrap)
            );
            assert_matches!(
                p,
                HeaderParser::Wrapped(n, v)
                    if n == "description"
                    && v == "If you have a very long line of text "
            );
        }

        #[test]
        fn line_prase_line_wrap_return_attribute() {
            let mut p = HeaderParser::Line;
            let raw = ":description: Write your docs in text, + \\";
            assert_matches!(
                p.parse_line(LineInput {
                    raw,
                    kind: LineKind::parse(raw),
                    number: NonZero::new(1).unwrap()
                }),
                Ok(HeaderLineKind::Wrap)
            );
            assert_matches!(
                p,
                HeaderParser::Wrapped(n, v)
                    if n == "description"
                    && v == "Write your docs in text,\n"
            );
        }

        #[test]
        fn author_line_prase_line_empty() {
            let mut p = HeaderParser::AuthorLine;
            let raw = "";
            assert_matches!(
                p.parse_line(LineInput {
                    raw,
                    kind: LineKind::parse(raw),
                    number: NonZero::new(2).unwrap()
                }),
                Ok(HeaderLineKind::End)
            );
            assert_matches!(p, HeaderParser::Line);
        }

        #[test]
        fn author_line_prase_line_an_author() {
            let mut p = HeaderParser::AuthorLine;
            let raw = "Kismet R. Lee <kismet@asciidoctor.org>";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(2).unwrap() }),
                Ok(HeaderLineKind::Authors(a))
                    if matches!(a.as_slice(), [Author { fullname, email: Some(email) }]
                        if fullname == "Kismet R. Lee"
                        && email == "kismet@asciidoctor.org")
            );
            assert_matches!(p, HeaderParser::RevisionLine);
        }

        #[test]
        fn author_line_prase_line_multiple_authors() {
            let mut p = HeaderParser::AuthorLine;
            let raw = "Kismet R. Lee <kismet@asciidoctor.org>; B. Steppenwolf; Pax Draeke <pax@asciidoctor.org>";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(2).unwrap() }),
                Ok(HeaderLineKind::Authors(a))
                    if matches!(
                        a.as_slice(),
                        [
                            Author { fullname: fullname1, email: Some(email1) },
                            Author { fullname: fullname2, email: None },
                            Author { fullname: fullname3, email: Some(email3) },
                        ]
                            if fullname1 == "Kismet R. Lee" && email1 == "kismet@asciidoctor.org"
                            && fullname2 == "B. Steppenwolf"
                            && fullname3 == "Pax Draeke" && email3 == "pax@asciidoctor.org")
            );
            assert_matches!(p, HeaderParser::RevisionLine);
        }

        #[test]
        fn author_line_prase_line_attribute() {
            let mut p = HeaderParser::AuthorLine;
            let raw = ":name-of-an-attribute: value of the attribute";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(2).unwrap() }),
                Ok(HeaderLineKind::Attribute(n, v))
                    if n == "name-of-an-attribute"
                    && v == "value of the attribute"
            );
            assert_matches!(p, HeaderParser::Line);
        }

        #[test]
        fn author_line_prase_line_preferred_unset_attribute() {
            let mut p = HeaderParser::AuthorLine;
            let raw = ":!name:";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(2).unwrap() }),
                Ok(HeaderLineKind::UnsetAttribute(n)) if n == "name"
            );
            assert_matches!(p, HeaderParser::Line);
        }

        #[test]
        fn author_line_prase_line_unset_attribute() {
            let mut p = HeaderParser::AuthorLine;
            let raw = ":name!:";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(2).unwrap() }),
                Ok(HeaderLineKind::UnsetAttribute(n)) if n == "name"
            );
            assert_matches!(p, HeaderParser::Line);
        }

        #[test]
        fn author_line_prase_line_clear_attribute() {
            let mut p = HeaderParser::AuthorLine;
            let raw = ":!name!:";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(2).unwrap() }),
                Ok(HeaderLineKind::ClearAttribute(n)) if n == "name"
            );
            assert_matches!(p, HeaderParser::Line);
        }

        #[test]
        fn author_line_prase_line_boolean_attribute() {
            let mut p = HeaderParser::AuthorLine;
            let raw = ":name-of-an-attribute:";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(2).unwrap() }),
                Ok(HeaderLineKind::Attribute(n, v))
                    if n == "name-of-an-attribute"
                    && v.is_empty()
            );
            assert_matches!(p, HeaderParser::Line);
        }

        #[test]
        fn author_line_prase_line_wrap_attribute() {
            let mut p = HeaderParser::AuthorLine;
            let raw = ":description: If you have a very long line of text \\";
            assert_matches!(
                p.parse_line(LineInput {
                    raw,
                    kind: LineKind::parse(raw),
                    number: NonZero::new(2).unwrap()
                }),
                Ok(HeaderLineKind::Wrap)
            );
            assert_matches!(
                p,
                HeaderParser::Wrapped(n, v)
                    if n == "description"
                    && v == "If you have a very long line of text "
            );
        }

        #[test]
        fn author_line_prase_line_wrap_return_attribute() {
            let mut p = HeaderParser::AuthorLine;
            let raw = ":description: Write your docs in text, + \\";
            assert_matches!(
                p.parse_line(LineInput {
                    raw,
                    kind: LineKind::parse(raw),
                    number: NonZero::new(2).unwrap()
                }),
                Ok(HeaderLineKind::Wrap)
            );
            assert_matches!(
                p,
                HeaderParser::Wrapped(n, v)
                    if n == "description"
                    && v == "Write your docs in text,\n"
            );
        }

        #[test]
        fn revision_line_prase_line_empty() {
            let mut p = HeaderParser::RevisionLine;
            let raw = "";
            assert_matches!(
                p.parse_line(LineInput {
                    raw,
                    kind: LineKind::parse(raw),
                    number: NonZero::new(3).unwrap()
                }),
                Ok(HeaderLineKind::End)
            );
            assert_matches!(p, HeaderParser::Line);
        }

        #[test]
        fn revision_line_prase_line_revision() {
            let mut p = HeaderParser::RevisionLine;
            let raw = "2.9, October 31, 2021: Fall incarnation";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(3).unwrap() }),
                Ok(HeaderLineKind::Revision(n, Some(d), Some(r)))
                    if n == "2.9"
                    && d == "October 31, 2021"
                    && r == "Fall incarnation"
            );
            assert_matches!(p, HeaderParser::Line);
        }

        #[test]
        fn revision_line_prase_line_revision_number_only() {
            let mut p = HeaderParser::RevisionLine;
            let raw = "v7.5";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(3).unwrap() }),
                Ok(HeaderLineKind::Revision(n, None, None)) if n == "7.5"
            );
            assert_matches!(p, HeaderParser::Line);
        }

        #[test]
        fn revision_line_prase_line_revision_number_and_date() {
            let mut p = HeaderParser::RevisionLine;
            let raw = "7.5, 1-29-2020";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(3).unwrap() }),
                Ok(HeaderLineKind::Revision(n, Some(d), None))
                    if n == "7.5"
                    && d == "1-29-2020"
            );
            assert_matches!(p, HeaderParser::Line);
        }

        #[test]
        fn revision_line_prase_line_revision_number_and_remark() {
            let mut p = HeaderParser::RevisionLine;
            let raw = "7.5: A new analysis";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(3).unwrap() }),
                Ok(HeaderLineKind::Revision(n, None, Some(r)))
                    if n == "7.5"
                    && r == "A new analysis"
            );
            assert_matches!(p, HeaderParser::Line);
        }

        #[test]
        fn revision_line_prase_line_revision_trim_prefix_characters() {
            let mut p = HeaderParser::RevisionLine;
            let raw = "LPR55, {docdate}: A Special ⚄ Edition";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(3).unwrap() }),
                Ok(HeaderLineKind::Revision(n, Some(d), Some(r)))
                    if n == "55"
                    && d == "{docdate}"
                    && r == "A Special ⚄ Edition"
            );
            assert_matches!(p, HeaderParser::Line);
        }

        #[test]
        fn revision_line_prase_line_attribute() {
            let mut p = HeaderParser::RevisionLine;
            let raw = ":name-of-an-attribute: value of the attribute";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(3).unwrap() }),
                Ok(HeaderLineKind::Attribute(n, v))
                    if n == "name-of-an-attribute"
                    && v == "value of the attribute"
            );
            assert_matches!(p, HeaderParser::Line);
        }

        #[test]
        fn revision_line_prase_line_preferred_unset_attribute() {
            let mut p = HeaderParser::RevisionLine;
            let raw = ":!name:";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(3).unwrap() }),
                Ok(HeaderLineKind::UnsetAttribute(n)) if n == "name"
            );
            assert_matches!(p, HeaderParser::Line);
        }

        #[test]
        fn revision_line_prase_line_unset_attribute() {
            let mut p = HeaderParser::RevisionLine;
            let raw = ":name!:";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(3).unwrap() }),
                Ok(HeaderLineKind::UnsetAttribute(n)) if n == "name"
            );
            assert_matches!(p, HeaderParser::Line);
        }

        #[test]
        fn revision_line_prase_line_clear_attribute() {
            let mut p = HeaderParser::RevisionLine;
            let raw = ":!name!:";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(3).unwrap() }),
                Ok(HeaderLineKind::ClearAttribute(n)) if n == "name"
            );
            assert_matches!(p, HeaderParser::Line);
        }

        #[test]
        fn revision_line_prase_line_boolean_attribute() {
            let mut p = HeaderParser::RevisionLine;
            let raw = ":name-of-an-attribute:";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(3).unwrap() }),
                Ok(HeaderLineKind::Attribute(n, v))
                    if n == "name-of-an-attribute"
                    && v.is_empty()
            );
            assert_matches!(p, HeaderParser::Line);
        }

        #[test]
        fn revision_line_prase_line_wrap_attribute() {
            let mut p = HeaderParser::RevisionLine;
            let raw = ":description: If you have a very long line of text \\";
            assert_matches!(
                p.parse_line(LineInput {
                    raw,
                    kind: LineKind::parse(raw),
                    number: NonZero::new(3).unwrap()
                }),
                Ok(HeaderLineKind::Wrap)
            );
            assert_matches!(
                p,
                HeaderParser::Wrapped(n, v)
                    if n == "description"
                    && v == "If you have a very long line of text "
            );
        }

        #[test]
        fn revision_line_prase_line_wrap_return_attribute() {
            let mut p = HeaderParser::RevisionLine;
            let raw = ":description: Write your docs in text, + \\";
            assert_matches!(
                p.parse_line(LineInput {
                    raw,
                    kind: LineKind::parse(raw),
                    number: NonZero::new(3).unwrap()
                }),
                Ok(HeaderLineKind::Wrap)
            );
            assert_matches!(
                p,
                HeaderParser::Wrapped(n, v)
                    if n == "description"
                    && v == "Write your docs in text,\n"
            );
        }

        #[test]
        fn wrapped_prase_line_attribute() {
            let mut p = HeaderParser::Wrapped("description".to_string(), "If you have a very long line of text that you need to substitute regularly in a document, you may find it easier to split the value neatly in the header ".to_string());
            let raw = "so it remains readable to folks looking at the AsciiDoc source.";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(2).unwrap() }),
                Ok(HeaderLineKind::Attribute(n, v))
                    if n == "description"
                    && v == "If you have a very long line of text that you need to substitute regularly in a document, you may find it easier to split the value neatly in the header so it remains readable to folks looking at the AsciiDoc source."
            );
            assert_matches!(p, HeaderParser::Line);
        }

        #[test]
        fn wrapped_prase_line_wrap_attribute() {
            let mut p = HeaderParser::Wrapped(
                "description".to_string(),
                "If you have a very long line of text ".to_string(),
            );
            let raw = "that you need to substitute regularly in a document, \\";
            assert_matches!(
                p.parse_line(LineInput {
                    raw,
                    kind: LineKind::parse(raw),
                    number: NonZero::new(2).unwrap()
                }),
                Ok(HeaderLineKind::Wrap)
            );
            assert_matches!(
                p,
                HeaderParser::Wrapped(n, v)
                    if n == "description"
                    && v == "If you have a very long line of text that you need to substitute regularly in a document, "
            );
        }

        #[test]
        fn wrapped_prase_line_wrap_return_attribute() {
            let mut p = HeaderParser::Wrapped(
                "description".to_string(),
                "Write your docs in text,\n".to_string(),
            );
            let raw = "AsciiDoc makes it easy, + \\";
            assert_matches!(
                p.parse_line(LineInput {
                    raw,
                    kind: LineKind::parse(raw),
                    number: NonZero::new(2).unwrap()
                }),
                Ok(HeaderLineKind::Wrap)
            );
            assert_matches!(
                p,
                HeaderParser::Wrapped(n, v)
                    if n == "description"
                    && v == "Write your docs in text,\nAsciiDoc makes it easy,\n"
            );
        }
    }

    mod section_parser {
        use super::*;
        use crate::asg::block::{BlockMacro, Break, BreakInfo, MacroBody};
        use std::num::NonZero;

        #[test]
        fn line_prase_line_empty() {
            let mut p = SectionParser::Line;
            let raw = "";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    0
                ),
                Ok(SectionLineKind::Skip)
            );
            assert_matches!(p, SectionParser::Line);
        }

        #[test]
        fn line_parse_line_attribute_line_caution() {
            let mut p = SectionParser::Line;
            let raw = "[CAUTION]";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    0
                ),
                Ok(SectionLineKind::Nest)
            );
            assert_matches!(
                p,
                SectionParser::MasqueradingParent(ParentVariant::Caution, positional, named, raw)
                    if matches!(&*positional, [style] if style == "CAUTION")
                    && named == HashMap::new()
                    && raw == "[CAUTION]"
            );
        }

        #[test]
        fn line_parse_line_attribute_line_important() {
            let mut p = SectionParser::Line;
            let raw = "[IMPORTANT]";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    0
                ),
                Ok(SectionLineKind::Nest)
            );
            assert_matches!(
                p,
                SectionParser::MasqueradingParent(ParentVariant::Important, positional, named, r)
                    if matches!(&*positional, [style] if style == "IMPORTANT")
                    && named == HashMap::new()
                    && r == "[IMPORTANT]"
            );
        }

        #[test]
        fn line_parse_line_attribute_line_note() {
            let mut p = SectionParser::Line;
            let raw = "[NOTE]";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    0
                ),
                Ok(SectionLineKind::Nest)
            );
            assert_matches!(
                p,
                SectionParser::MasqueradingParent(ParentVariant::Note, positional, named, r)
                    if matches!(&*positional, [style] if style == "NOTE")
                    && named == HashMap::new()
                    && r == "[NOTE]"
            );
        }

        #[test]
        fn line_parse_line_attribute_line_tip() {
            let mut p = SectionParser::Line;
            let raw = "[TIP]";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    0
                ),
                Ok(SectionLineKind::Nest)
            );
            assert_matches!(
                p,
                SectionParser::MasqueradingParent(ParentVariant::Tip, positional, named, r)
                    if matches!(&*positional, [style] if style == "TIP")
                    && named == HashMap::new()
                    && r == "[TIP]"
            );
        }

        #[test]
        fn line_parse_line_attribute_line_warning() {
            let mut p = SectionParser::Line;
            let raw = "[WARNING]";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    0
                ),
                Ok(SectionLineKind::Nest)
            );
            assert_matches!(
                p,
                SectionParser::MasqueradingParent(ParentVariant::Warning, positional, named, r)
                    if matches!(&*positional, [style] if style == "WARNING")
                    && named == HashMap::new()
                    && r == "[WARNING]"
            );
        }

        #[test]
        fn line_parse_line_attribute_line_example() {
            let mut p = SectionParser::Line;
            let raw = "[example]";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    0
                ),
                Ok(SectionLineKind::Nest)
            );
            assert_matches!(
                p,
                SectionParser::MasqueradingParent(ParentVariant::Example, positional, named, r)
                    if matches!(&*positional, [style] if style == "example")
                    && named == HashMap::new()
                    && r == "[example]"
            );
        }

        #[test]
        fn line_parse_line_attribute_line_sidebar() {
            let mut p = SectionParser::Line;
            let raw = "[sidebar]";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    0
                ),
                Ok(SectionLineKind::Nest)
            );
            assert_matches!(
                p,
                SectionParser::MasqueradingParent(ParentVariant::Sidebar, positional, named, r)
                    if matches!(&*positional, [style] if style == "sidebar")
                    && named == HashMap::new()
                    && r == "[sidebar]"
            );
        }

        #[test]
        fn line_parse_line_attribute_line_quote() {
            let mut p = SectionParser::Line;
            let raw = "[quote]";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    0
                ),
                Ok(SectionLineKind::Nest)
            );
            assert_matches!(
                p,
                SectionParser::MasqueradingParent(ParentVariant::Quote, positional, named, r)
                    if matches!(&*positional, [style] if style == "quote")
                    && named == HashMap::new()
                    && r == "[quote]"
            );
        }

        #[test]
        fn line_parse_line_attribute_line_open() {
            let mut p = SectionParser::Line;
            let raw = "[open]";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    0
                ),
                Ok(SectionLineKind::Nest)
            );
            assert_matches!(
                p,
                SectionParser::MasqueradingParent(ParentVariant::Open, positional, named, r)
                    if matches!(&*positional, [style] if style == "open")
                    && named == HashMap::new()
                    && r == "[open]"
            );
        }

        #[test]
        fn line_parse_line_attribute_line_listing() {
            let mut p = SectionParser::Line;
            let raw = "[listing]";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    0
                ),
                Ok(SectionLineKind::Nest)
            );
            assert_matches!(
                p,
                SectionParser::MasqueradingLeaf(LeafVariant::Listing, positional, named, r)
                    if matches!(&*positional, [style] if style == "listing")
                    && named == HashMap::new()
                    && r == "[listing]"
            );
        }

        #[test]
        fn line_parse_line_attribute_line_literal() {
            let mut p = SectionParser::Line;
            let raw = "[literal]";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    0
                ),
                Ok(SectionLineKind::Nest)
            );
            assert_matches!(
                p,
                SectionParser::MasqueradingLeaf(LeafVariant::Literal, positional, named, r)
                    if matches!(&*positional, [style] if style == "literal")
                    && named == HashMap::new()
                    && r == "[literal]"
            );
        }

        #[test]
        fn line_parse_line_attribute_line_source() {
            let mut p = SectionParser::Line;
            let raw = "[source]";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    0
                ),
                Ok(SectionLineKind::Nest)
            );
            assert_matches!(
                p,
                SectionParser::MasqueradingLeaf(LeafVariant::Source, positional, named, r)
                    if matches!(&*positional, [style] if style == "source")
                    && named == HashMap::new()
                    && r == "[source]"
            );
        }

        #[test]
        fn line_parse_line_attribute_line_pass() {
            let mut p = SectionParser::Line;
            let raw = "[pass]";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    0
                ),
                Ok(SectionLineKind::Nest)
            );
            assert_matches!(
                p,
                SectionParser::MasqueradingLeaf(LeafVariant::Passthrough, positional, named, r)
                    if matches!(&*positional, [style] if style == "pass")
                    && named == HashMap::new()
                    && r == "[pass]"
            );
        }

        #[test]
        fn line_parse_line_attribute_line_stem() {
            let mut p = SectionParser::Line;
            let raw = "[stem]";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    0
                ),
                Ok(SectionLineKind::Nest)
            );
            assert_matches!(
                p,
                SectionParser::MasqueradingLeaf(LeafVariant::Stem, positional, named, r)
                    if matches!(&*positional, [style] if style == "stem")
                    && named == HashMap::new()
                    && r == "[stem]"
            );
        }

        #[test]
        fn line_parse_line_attribute_line_verse() {
            let mut p = SectionParser::Line;
            let raw = "[verse]";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    0
                ),
                Ok(SectionLineKind::Nest)
            );
            assert_matches!(
                p,
                SectionParser::MasqueradingLeaf(LeafVariant::Verse, positional, named, r)
                    if matches!(&*positional, [style] if style == "verse")
                    && named == HashMap::new()
                    && r == "[verse]"
            );
        }

        #[test]
        fn line_parse_line_attribute_line_comment() {
            let mut p = SectionParser::Line;
            let raw = "[comment]";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    0
                ),
                Ok(SectionLineKind::Nest)
            );
            assert_matches!(
                p,
                SectionParser::MasqueradingComment(positional, named, r)
                    if matches!(&*positional, [style] if style == "comment")
                    && named == HashMap::new()
                    && r == "[comment]"
            );
        }

        #[test]
        fn line_parse_line_example_delimiter() {
            let mut p = SectionParser::Line;
            let raw = "=====";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    0
                ),
                Ok(SectionLineKind::Nest)
            );
            assert_matches!(
                p,
                SectionParser::Delimited(parser, ParentVariant::Example, delimiter, body)
                    if matches!(*parser, ParentParser::Line)
                    && delimiter == "====="
                    && matches!(body[..], [])
            );
        }

        #[test]
        fn line_parse_line_sidebar_delimiter() {
            let mut p = SectionParser::Line;
            let raw = "*****";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    0
                ),
                Ok(SectionLineKind::Nest)
            );
            assert_matches!(
                p,
                SectionParser::Delimited(parser, ParentVariant::Sidebar, delimiter, body)
                    if matches!(*parser, ParentParser::Line)
                    && delimiter == "*****"
                    && matches!(body[..], [])
            );
        }

        #[test]
        fn line_parse_line_quote_delimiter() {
            let mut p = SectionParser::Line;
            let raw = "_____";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    0
                ),
                Ok(SectionLineKind::Nest)
            );
            assert_matches!(
                p,
                SectionParser::Delimited(parser, ParentVariant::Quote, delimiter, body)
                    if matches!(*parser, ParentParser::Line)
                    && delimiter == "_____"
                    && matches!(body[..], [])
            );
        }

        #[test]
        fn line_parse_line_open_delimiter() {
            let mut p = SectionParser::Line;
            let raw = "~~~~~";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    0
                ),
                Ok(SectionLineKind::Nest)
            );
            assert_matches!(
                p,
                SectionParser::Delimited(parser, ParentVariant::Open, delimiter, body)
                    if matches!(*parser, ParentParser::Line)
                    && delimiter == "~~~~~"
                    && matches!(body[..], [])
            );
        }

        #[test]
        fn line_parse_line_listing_delimiter() {
            let mut p = SectionParser::Line;
            let raw = "-----";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    0
                ),
                Ok(SectionLineKind::Nest)
            );
            assert_matches!(
                p,
                SectionParser::DelimitedLeaf(LeafVariant::Listing, delimiter, body)
                    if delimiter == "-----"
                    && matches!(body[..], [])
            );
        }

        #[test]
        fn line_parse_line_literal_delimiter() {
            let mut p = SectionParser::Line;
            let raw = ".....";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    0
                ),
                Ok(SectionLineKind::Nest)
            );
            assert_matches!(
                p,
                SectionParser::DelimitedLeaf(LeafVariant::Literal, delimiter, body)
                    if delimiter == "....."
                    && matches!(body[..], [])
            );
        }

        #[test]
        fn line_parse_line_pass_delimiter() {
            let mut p = SectionParser::Line;
            let raw = "+++++";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    0
                ),
                Ok(SectionLineKind::Nest)
            );
            assert_matches!(
                p,
                SectionParser::DelimitedLeaf(LeafVariant::Passthrough, delimiter, body)
                    if delimiter == "+++++"
                    && matches!(body[..], [])
            );
        }

        #[test]
        fn line_prase_line_block_image_macro() {
            let mut p = SectionParser::Line;
            let raw = "image::sunset.jpg[]";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(1).unwrap() }, 0, 0),
                Ok(SectionLineKind::NestedEnd(SectionOrBlock::Block(b)))
                    if matches!(
                        &*b,
                        Block::Macro(BlockMacro::Image(MacroBody { target: Some(t), .. }))
                            if t == "sunset.jpg"
                    )
            );
            assert_matches!(p, SectionParser::Line);
        }

        #[test]
        fn line_prase_line_block_video_macro() {
            let mut p = SectionParser::Line;
            let raw = "video::video-file.mp4[]";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(1).unwrap() }, 0, 0),
                Ok(SectionLineKind::NestedEnd(SectionOrBlock::Block(b)))
                    if matches!(
                        &*b,
                        Block::Macro(BlockMacro::Video(MacroBody { target: Some(t), .. }))
                            if t == "video-file.mp4"
                    )
            );
            assert_matches!(p, SectionParser::Line);
        }

        #[test]
        fn line_prase_line_block_audio_macro() {
            let mut p = SectionParser::Line;
            let raw = "audio::ocean-waves.wav[]";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(1).unwrap() }, 0, 0),
                Ok(SectionLineKind::NestedEnd(SectionOrBlock::Block(b)))
                    if matches!(
                        &*b,
                        Block::Macro(BlockMacro::Audio(MacroBody { target: Some(t), .. }))
                            if t == "ocean-waves.wav"
                    )
            );
            assert_matches!(p, SectionParser::Line);
        }

        #[test]
        fn line_prase_line_block_table_of_contents_macro() {
            let mut p = SectionParser::Line;
            let raw = "toc::[]";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(1).unwrap() }, 0, 0),
                Ok(SectionLineKind::NestedEnd(SectionOrBlock::Block(b)))
                    if matches!(*b, Block::Macro(BlockMacro::Toc(MacroBody { target: None, .. })))
            );
            assert_matches!(p, SectionParser::Line);
        }

        #[test]
        fn line_prase_line_page_break() {
            let mut p = SectionParser::Line;
            let raw = "<<<";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    1
                ),
                Ok(SectionLineKind::Nest)
            );
            assert_matches!(p, SectionParser::Break(BreakVariant::Page, _loc));
        }

        #[test]
        fn line_prase_line_page_break_no_empty_line_offset() {
            let mut p = SectionParser::Line;
            let raw = "<<<";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    0
                ),
                Ok(SectionLineKind::Nest)
            );
            assert_matches!(p, SectionParser::Paragraph(l, _loc) if l == "<<<");
        }

        #[test]
        fn line_prase_line_thematic_break() {
            let mut p = SectionParser::Line;
            let raw = "'''";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    1
                ),
                Ok(SectionLineKind::Nest)
            );
            assert_matches!(p, SectionParser::Break(BreakVariant::Thematic, _loc));
        }

        #[test]
        fn line_prase_line_thematic_break_no_empty_line_offset() {
            let mut p = SectionParser::Line;
            let raw = "'''";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    0
                ),
                Ok(SectionLineKind::Nest)
            );
            assert_matches!(p, SectionParser::Paragraph(l, _loc) if l == "'''");
        }

        #[test]
        fn attributed_parse_line_listing_delimiter() {
            let mut p = SectionParser::Attributed(
                Box::new(["".to_string(), "ruby".to_string(), "linenums".to_string()]),
                HashMap::from([("id".to_string(), "hello".to_string())]),
                "[,ruby,linenums,id=\"hello\"]".to_string(),
            );
            let raw = "----";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0,
                    0
                ),
                Ok(SectionLineKind::Nest)
            );
            assert_matches!(
                p,
                SectionParser::DelimitedLeaf(LeafVariant::Listing, delimiter, body)
                    if delimiter == "----"
                    && matches!(body[..], [])
            );
        }

        #[test]
        fn break_page_prase_line_empty() {
            let mut p = SectionParser::Break(
                BreakVariant::Page,
                Location::new(NonZero::new(2).unwrap(), "<<<"),
            );
            let raw = "";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(3).unwrap() }, 0, 0),
                Ok(SectionLineKind::NestedEnd(SectionOrBlock::Block(b)))
                    if matches!(*b, Block::Break(Break::Page(BreakInfo { .. })))
            );
            assert_matches!(p, SectionParser::Line);
        }

        #[test]
        fn break_thematic_prase_line_empty() {
            let mut p = SectionParser::Break(
                BreakVariant::Thematic,
                Location::new(NonZero::new(2).unwrap(), "'''"),
            );
            let raw = "";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(3).unwrap() }, 0, 0),
                Ok(SectionLineKind::NestedEnd(SectionOrBlock::Block(b)))
                    if matches!(*b, Block::Break(Break::Thematic(BreakInfo { .. })))
            );
            assert_matches!(p, SectionParser::Line);
        }
    }

    mod parent_parser {
        use super::*;
        use crate::asg::{Inline, InlineLiteral, Inlines, LiteralValue};
        use std::num::NonZero;

        #[test]
        fn line_prase_line_empty() {
            let mut p = ParentParser::Line;
            let raw = "";
            assert_matches!(
                p.parse_line(
                    LineInput {
                        raw,
                        kind: LineKind::parse(raw),
                        number: NonZero::new(1).unwrap()
                    },
                    0
                ),
                Ok(ParentLineKind::Skip)
            );
            assert_matches!(p, ParentParser::Line);
        }

        #[test]
        fn line_prase_line_heading() {
            let mut p = ParentParser::Line;
            let raw = "== Discrete Heading";
            assert_matches!(
                p.parse_line(LineInput { raw, kind: LineKind::parse(raw), number: NonZero::new(1).unwrap() }, 0),
                Ok(ParentLineKind::NestedEnd(b))
                    if matches!(&*b, Block::Heading(DiscreteHeading {
                        level,
                        title: Inlines(title),
                        ..
                    })
                        if *level == 1
                        && matches!(
                            title.as_slice(),
                            [Inline::Literal(InlineLiteral::Text(LiteralValue { value, .. }))]
                                if value == "Discrete Heading"
                        )
                    )
            );
            assert_matches!(p, ParentParser::Line);
        }
    }
}
