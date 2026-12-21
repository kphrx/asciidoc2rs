#![doc = include_str!("../README.md")]

pub mod asg;
mod parser;
use asg::block::{Author, Document, DocumentHeader, SectionOrBlock, TitleAndAuthors};
use asg::{Inlines, NonEmptyVec};
use parser::{HeaderLineKind, HeaderParser, SectionLineKind, SectionParser};
use std::collections::HashMap;
use std::error::Error;
use std::mem;
use std::num::NonZeroUsize;
use std::str::FromStr;

#[derive(Debug, Clone, Default)]
pub enum Doctype {
    #[default]
    Article,
    Book,
    Manpage,
}

#[derive(Debug)]
enum LineKind {
    Unknown,
    Empty,
    CommentMarker,
    CommentDelimiter(String),
    ExampleDelimiter(String),
    SidebarDelimiter(String),
    QuoteDelimiter(String),
    ListingDelimiter(String),
    LiteralDelimiter(String),
    PassthroughDelimiter(String),
    OpenDelimiter(String),
    HeadingMarker {
        level: usize,
        title: String,
    },
    UnorderedListMarker {
        marker: String,
        principal: String,
    },
    OrderedListMarker {
        marker: String,
        principal: String,
    },
    OffsetOrderedListMarker {
        offset: usize,
        principal: String,
    },
    CalloutListMarker {
        principal: String,
    },
    OffsetCalloutListMarker {
        offset: usize,
        principal: String,
    },
    DescriptionListMarker {
        marker: String,
        term: String,
        principal: Option<String>,
    },
    AttributeLine(Box<[String]>, HashMap<String, String>),
    ClearDocumentAttribute(String),
    UnsetDocumentAttribute(String),
    BooleanDocumentAttribute(String),
    DocumentAttribute(String, String),
    BlockMacro(String, String, Box<[String]>, HashMap<String, String>),
    ThematicBreak,
    PageBreak,
    InterruptingLine,
}

impl LineKind {
    fn parse(line: &str) -> Self {
        let line = line.trim_end_matches(' ');

        if line.is_empty() {
            return Self::Empty;
        }

        if line.starts_with("////") && !line.contains(|c: char| c != '/') {
            return Self::CommentDelimiter(line.to_owned());
        }

        if line.starts_with("//") && !line.starts_with("///") {
            return Self::CommentMarker;
        }

        if line.starts_with("====") && !line.contains(|c: char| c != '=') {
            return Self::ExampleDelimiter(line.to_owned());
        }

        if line.starts_with("****") && !line.contains(|c: char| c != '*') {
            return Self::SidebarDelimiter(line.to_owned());
        }

        if line.starts_with("____") && !line.contains(|c: char| c != '_') {
            return Self::QuoteDelimiter(line.to_owned());
        }

        if line.starts_with("----") && !line.contains(|c: char| c != '-') {
            return Self::ListingDelimiter(line.to_owned());
        }

        if line.starts_with("....") && !line.contains(|c: char| c != '.') {
            return Self::LiteralDelimiter(line.to_owned());
        }

        if line.starts_with("++++") && !line.contains(|c: char| c != '+') {
            return Self::PassthroughDelimiter(line.to_owned());
        }

        if line == "--" || (line.starts_with("~~~~") && !line.contains(|c: char| c != '~')) {
            return Self::OpenDelimiter(line.to_owned());
        }

        if let Some((marker, title)) = line.split_once("= ") {
            if marker.is_empty() || !marker.contains(|c: char| c != '=') {
                return Self::HeadingMarker {
                    level: marker.len(),
                    title: title.to_owned(),
                };
            }
        }

        if let Some((marker, principal)) = line.trim_start_matches(['\t', ' ']).split_once("* ") {
            let principal = principal.trim_start_matches(' ').to_string();
            if !marker.contains(|c: char| c != '*') {
                return Self::UnorderedListMarker {
                    marker: format!("{}*", marker),
                    principal,
                };
            }
        }

        if let Some((marker, principal)) = line.trim_start_matches(['\t', ' ']).split_once("- ") {
            let principal = principal.trim_start_matches(' ').to_string();
            // Unknown `-` list marker can be repeated infinitely.
            if marker.is_empty() {
                return Self::UnorderedListMarker {
                    marker: "-".to_string(),
                    principal,
                };
            }
        }

        if let Some((marker, principal)) = line.trim_start_matches(['\t', ' ']).split_once(". ") {
            let principal = principal.trim_start_matches(' ').to_string();

            if marker.is_empty() || !marker.contains(|c: char| c != '.') {
                return Self::OrderedListMarker {
                    marker: format!("{}.", marker),
                    principal,
                };
            }

            if !marker.contains(|c: char| !c.is_ascii_digit()) && !marker.starts_with('0') {
                return Self::OffsetOrderedListMarker {
                    offset: usize::from_str(marker).unwrap(),
                    principal,
                };
            }
        }

        if let Some((marker, principal)) = line
            .trim_start_matches(['\t', ' '])
            .strip_prefix('<')
            .and_then(|l| l.split_once("> "))
        {
            let principal = principal.trim_start_matches(' ').to_string();
            if marker == "." {
                return Self::CalloutListMarker { principal };
            }

            if !marker.contains(|c: char| !c.is_ascii_digit()) && !marker.starts_with('0') {
                return Self::OffsetCalloutListMarker {
                    offset: usize::from_str(marker).unwrap(),
                    principal,
                };
            }
        }

        if let Some(attrlist) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            let (positional, named) = Self::parse_attrlist(attrlist);
            return Self::AttributeLine(positional, named);
        }

        if let Some(docattr) = line.strip_prefix(':').and_then(|l| l.strip_suffix(':')) {
            if let Some(cleardocattr) = docattr.strip_prefix('!').and_then(|a| a.strip_suffix('!'))
            {
                /*
                 * NOTE: Asciidoctor
                 *
                 * > **FI** Introduce `!name!` to clear an attribute so it’s like it was never declared (this is different from unsetting it).
                 */
                if Self::validate_document_attrname(cleardocattr) {
                    return Self::ClearDocumentAttribute(cleardocattr.to_string());
                }
            }

            if let Some(unsetdocattr) = docattr.strip_prefix('!') {
                if Self::validate_document_attrname(unsetdocattr) {
                    return Self::UnsetDocumentAttribute(unsetdocattr.to_string());
                }
            }

            if let Some(unsetdocattr) = docattr.strip_suffix('!') {
                if Self::validate_document_attrname(unsetdocattr) {
                    return Self::UnsetDocumentAttribute(unsetdocattr.to_string());
                }
            }

            if Self::validate_document_attrname(docattr) {
                return Self::BooleanDocumentAttribute(docattr.to_string());
            }
        }

        if let Some((docattr_name, docattr_value)) =
            line.strip_prefix(':').and_then(|a| a.split_once(": "))
        {
            if Self::validate_document_attrname(docattr_name) {
                return Self::DocumentAttribute(
                    docattr_name.to_string(),
                    docattr_value.to_string(),
                );
            }
        }

        if line == "<<<" {
            return Self::PageBreak;
        }

        if line == "'''" {
            return Self::ThematicBreak;
        }

        if line == "+" {
            return Self::InterruptingLine;
        }

        if let Some((macro_name, Some((macro_target, Some(macro_attrlist))))) =
            line.split_once("::").map(|(name, target_and_attrlist)| {
                (
                    name,
                    target_and_attrlist
                        .split_once('[')
                        .map(|(target, attrlist)| (target, attrlist.strip_suffix(']'))),
                )
            })
        {
            if !macro_name.contains(|c: char| !c.is_ascii_alphabetic()) {
                let (positional, named) = Self::parse_attrlist(macro_attrlist);
                return Self::BlockMacro(
                    macro_name.to_string(),
                    macro_target.to_string(),
                    positional,
                    named,
                );
            }
        }

        if let Some((dlist_term, primary_text)) = line.split_once(":: ") {
            let dlist_term = dlist_term.trim_start_matches(['\t', ' ']);
            let term = dlist_term.trim_end_matches(':').to_owned();
            let principal = Some(primary_text.trim_start_matches(' ').to_owned());
            if !term.ends_with(' ') {
                let marker = ":".repeat(dlist_term.len() - term.len() + 2);

                return Self::DescriptionListMarker {
                    marker,
                    term,
                    principal,
                };
            }
        }

        if line.ends_with("::") {
            let dlist_term = line.trim_start_matches(['\t', ' ']);
            let term = dlist_term.trim_end_matches(':').to_owned();
            let marker = ":".repeat(dlist_term.len() - term.len());

            return Self::DescriptionListMarker {
                marker,
                term,
                principal: None,
            };
        }

        Self::Unknown
    }

    fn parse_attrlist(attrlist: &str) -> (Box<[String]>, HashMap<String, String>) {
        enum State {
            Unquoted,
            SingleQuoted(String),
            DoubleQuoted(String),
            EscapedSingle(String),
            EscapedDouble(String),
        }
        let mut state = State::Unquoted;
        let value = &mut String::new();
        let mut positional = vec![];
        let mut named = HashMap::new();
        let mut single_quote_chars = attrlist.chars().filter(|c| *c == '\'').count();
        let mut double_quote_chars = attrlist.chars().filter(|c| *c == '"').count();
        for c in attrlist.chars() {
            match state {
                State::Unquoted => match c {
                    '\'' => {
                        if single_quote_chars > 0 {
                            single_quote_chars -= 1;
                            state = State::SingleQuoted(String::new());
                        } else {
                            value.push(c);
                        }
                    }
                    '"' => {
                        if double_quote_chars > 0 {
                            double_quote_chars -= 1;
                            state = State::DoubleQuoted(String::new());
                        } else {
                            value.push(c);
                        }
                    }
                    ',' => {
                        let item = mem::take(value);
                        if let Some((name, value)) = item.split_once('=') {
                            named.insert(name.to_string(), value.to_string());
                        } else {
                            positional.push(item);
                        }
                    }
                    _ => {
                        value.push(c);
                    }
                },
                State::SingleQuoted(ref mut v) => match c {
                    '\\' => {
                        state = State::EscapedSingle(mem::take(v));
                    }
                    '\'' => {
                        if single_quote_chars > 0 {
                            value.push_str(v);
                        } else {
                            value.push_str(&format!("'{}'", v.replace("'", "\\'")));
                        }
                        single_quote_chars = single_quote_chars.saturating_sub(1);
                        state = State::Unquoted;
                    }
                    '"' => {
                        double_quote_chars = double_quote_chars.saturating_sub(1);
                        v.push(c);
                    }
                    ',' => {
                        if single_quote_chars > 0 {
                            v.push(c);
                        } else {
                            value.push_str(&format!("'{}'", v.replace("'", "\\'")));
                            let item = mem::take(value);
                            if let Some((name, value)) = item.split_once('=') {
                                named.insert(name.to_string(), value.to_string());
                            } else {
                                positional.push(item);
                            }
                            state = State::Unquoted;
                        }
                    }
                    _ => {
                        v.push(c);
                    }
                },
                State::DoubleQuoted(ref mut v) => match c {
                    '\\' => {
                        state = State::EscapedDouble(mem::take(v));
                    }
                    '\'' => {
                        single_quote_chars = single_quote_chars.saturating_sub(1);
                        v.push(c);
                    }
                    '"' => {
                        if double_quote_chars > 0 {
                            value.push_str(v);
                        } else {
                            value.push_str(&format!("\"{}\"", v.replace("\"", "\\\"")));
                        }
                        double_quote_chars = double_quote_chars.saturating_sub(1);
                        state = State::Unquoted;
                    }
                    ',' => {
                        if double_quote_chars > 0 {
                            v.push(c);
                        } else {
                            value.push_str(&format!("\"{}\"", v.replace("\"", "\\\"")));
                            let item = mem::take(value);
                            if let Some((name, value)) = item.split_once('=') {
                                named.insert(name.to_string(), value.to_string());
                            } else {
                                positional.push(item);
                            }
                            state = State::Unquoted;
                        }
                    }
                    _ => {
                        v.push(c);
                    }
                },
                State::EscapedSingle(mut v) => {
                    match c {
                        '\'' => {
                            single_quote_chars = single_quote_chars.saturating_sub(1);
                            v.push('\'');
                        }
                        '"' => {
                            double_quote_chars = double_quote_chars.saturating_sub(1);
                            v.push('\\');
                            v.push(c);
                        }
                        _ => {
                            v.push('\\');
                            v.push(c);
                        }
                    }
                    state = State::SingleQuoted(v);
                }
                State::EscapedDouble(mut v) => {
                    match c {
                        '\'' => {
                            single_quote_chars = single_quote_chars.saturating_sub(1);
                            v.push('\\');
                            v.push(c);
                        }
                        '"' => {
                            double_quote_chars = double_quote_chars.saturating_sub(1);
                            v.push('"');
                        }
                        _ => {
                            v.push('\\');
                            v.push(c);
                        }
                    }
                    state = State::DoubleQuoted(v);
                }
            }
        }
        let item = mem::take(value);
        if let Some((name, value)) = item.split_once('=') {
            named.insert(name.to_string(), value.to_string());
        } else {
            positional.push(item);
        }

        (positional.into(), named)
    }

    fn validate_document_attrname(name: &str) -> bool {
        name.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
            && !name.starts_with(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '-')
    }
}

#[derive(Default)]
pub struct Parser<'input> {
    text: &'input str,
    doctype: Doctype,
    state: State,
}

enum LineResult {
    Ok,
    Reprocess(LineKind),
}

struct LineInput<'input> {
    raw: &'input str,
    kind: LineKind,
    number: NonZeroUsize,
}

impl<'input> Parser<'input> {
    pub fn new(text: &'input str) -> Self {
        Self {
            text,
            ..Default::default()
        }
    }

    pub fn new_with_doctype(text: &'input str, doctype: Doctype) -> Self {
        Self {
            text,
            doctype,
            ..Default::default()
        }
    }

    pub fn parse_to_inlines(self) -> Result<Inlines, String> {
        Ok(Inlines::new_with_text(self.text))
    }

    pub fn parse_to_asg(mut self) -> Result<Document, String> {
        let mut empty_count = 0usize;
        for (index, line) in self.text.lines().enumerate() {
            let mut kind = LineKind::parse(line);
            let is_empty = matches!(kind, LineKind::Empty);
            while let LineResult::Reprocess(return_kind) = self.push_line(
                LineInput {
                    raw: line,
                    kind,
                    number: NonZeroUsize::new(index + 1).unwrap(),
                },
                empty_count,
            )? {
                kind = return_kind;
            }
            if is_empty {
                empty_count += 1;
            } else if empty_count != 0 {
                empty_count = 0;
            }
        }
        let doc = self.finish()?;

        Ok(doc)
    }

    fn push_line(&mut self, input: LineInput, empty_count: usize) -> Result<LineResult, String> {
        match self.state {
            State::Start => match input.kind {
                LineKind::Empty | LineKind::CommentMarker => Ok(LineResult::Ok),
                line_kind => {
                    self.state = State::Header(Default::default(), Default::default());
                    Ok(LineResult::Reprocess(line_kind))
                }
            },
            State::Header(ref mut parser, ref mut header) => match parser.parse_line(input)? {
                HeaderLineKind::NotHeader(line_kind) => {
                    if matches!(self.doctype, Doctype::Manpage)
                        && header
                            .clone()
                            .and_then(|h| h.header)
                            .and_then(|t| t.title)
                            .is_none()
                    {
                        Err("require document title for doctype-manpage".to_string())
                    } else {
                        let doc = Document::new_with_header(header.as_deref().cloned());
                        self.state = State::Body(Default::default(), Box::new(doc));
                        Ok(LineResult::Reprocess(line_kind))
                    }
                }
                HeaderLineKind::End => {
                    if matches!(self.doctype, Doctype::Manpage)
                        && header
                            .clone()
                            .and_then(|h| h.header)
                            .and_then(|t| t.title)
                            .is_none()
                    {
                        Err("require document title for doctype-manpage".to_string())
                    } else {
                        let doc = Document::new_with_header(header.as_deref().cloned());
                        self.state = State::Body(Default::default(), Box::new(doc));
                        Ok(LineResult::Ok)
                    }
                }
                HeaderLineKind::Title(title, line_kind) => {
                    if let Some(DocumentHeader {
                        header: Some(TitleAndAuthors { title: Some(_), .. }),
                        ..
                    }) = header.as_deref()
                    {
                        if matches!(self.doctype, Doctype::Book) {
                            let doc = Document::new_with_header(header.as_deref().cloned());
                            self.state = State::Body(Default::default(), Box::new(doc));
                            Ok(LineResult::Reprocess(line_kind))
                        } else {
                            Err("level 0 sections can only be used when doctype is book"
                                .to_string())
                        }
                    } else if let Some(DocumentHeader {
                        header: ref mut title_and_authors,
                        ..
                    }) = header.as_deref_mut()
                    {
                        if let Some(taa) = title_and_authors {
                            taa.title = Some(Inlines::new_with_text(&title));
                            Ok(LineResult::Ok)
                        } else {
                            *title_and_authors = Some(TitleAndAuthors {
                                title: Some(Inlines::new_with_text(&title)),
                                ..Default::default()
                            });
                            Ok(LineResult::Ok)
                        }
                    } else {
                        *header = Some(Box::new(DocumentHeader {
                            header: Some(TitleAndAuthors {
                                title: Some(Inlines::new_with_text(&title)),
                                ..Default::default()
                            }),
                            ..Default::default()
                        }));
                        Ok(LineResult::Ok)
                    }
                }
                HeaderLineKind::Authors(authors) => {
                    let a = authors
                        .into_iter()
                        .map(|a| Author {
                            fullname: Some(a.fullname),
                            address: a.email,
                            ..Default::default()
                        })
                        .collect();
                    let Some(DocumentHeader {
                        header: Some(ref mut title_and_authors),
                        ..
                    }) = header.as_deref_mut()
                    else {
                        unreachable!("HeaderParser can only return HeaderLineKind::Authors after processing the title.")
                    };
                    title_and_authors.authors = NonEmptyVec::new(a);
                    Ok(LineResult::Ok)
                }
                HeaderLineKind::Revision(number, date, remark) => {
                    let Some(DocumentHeader {
                        attributes: ref mut attrs,
                        ..
                    }) = header.as_deref_mut()
                    else {
                        unreachable!("HeaderParser can only return HeaderLineKind::Revision after processing the authors line.")
                    };
                    attrs.insert("revnumber".to_string(), Some(number));
                    if let Some(d) = date {
                        attrs.insert("revdate".to_string(), Some(d));
                    }
                    if let Some(r) = remark {
                        attrs.insert("revremark".to_string(), Some(r));
                    }
                    Ok(LineResult::Ok)
                }
                HeaderLineKind::Attribute(name, value) => {
                    if let Some(DocumentHeader {
                        attributes: ref mut attrs,
                        ..
                    }) = header.as_deref_mut()
                    {
                        attrs.insert(name, Some(value));
                    } else {
                        let mut attrs = HashMap::new();
                        attrs.insert(name, Some(value));
                        *header = Some(Box::new(DocumentHeader {
                            attributes: attrs,
                            ..Default::default()
                        }));
                    }
                    Ok(LineResult::Ok)
                }
                HeaderLineKind::UnsetAttribute(name) => {
                    /*
                     * NOTE: In JSON Schema, the attribute allows either `string` or `null`. `false` is not allowed, and it is unclear whether the string `"false"` is what it is intended to mean, so this case is treated as a "hard unset".
                     *
                     * > Attributes set via the API can have the value `false` or `null` (or equivalent for the programming language, such as `nil` or `undefined`).
                     * > - The value `false` means to soft unset the attribute on the document.
                     * > - The value `null` means to hard unset the attribute on the document.
                     */
                    if let Some(DocumentHeader {
                        attributes: ref mut attrs,
                        ..
                    }) = header.as_deref_mut()
                    {
                        attrs.insert(name, None);
                    } else {
                        let mut attrs = HashMap::new();
                        attrs.insert(name, None);
                        *header = Some(Box::new(DocumentHeader {
                            attributes: attrs,
                            ..Default::default()
                        }));
                    }
                    Ok(LineResult::Ok)
                }
                HeaderLineKind::ClearAttribute(name) => {
                    if let Some(DocumentHeader {
                        attributes: ref mut attrs,
                        ..
                    }) = header.as_deref_mut()
                    {
                        attrs.remove(&name);
                    } else {
                        *header = Some(Default::default());
                    }
                    Ok(LineResult::Ok)
                }
                HeaderLineKind::Wrap | HeaderLineKind::Comment => Ok(LineResult::Ok),
            },
            State::Body(ref mut parser, ref mut doc) => {
                match parser.parse_line(input, 0, empty_count)? {
                    SectionLineKind::End(0, title) => {
                        match self.doctype {
                            Doctype::Book => {
                                *parser = SectionParser::Section(
                                    Default::default(),
                                    0,
                                    title,
                                    Vec::with_capacity(0),
                                );
                                Ok(LineResult::Ok)
                            }
                            _ => Err("level 0 sections can only be used when doctype is book"
                                .to_string()),
                        }
                    }
                    SectionLineKind::End(..) => unreachable!(),
                    SectionLineKind::SectionEnd(section, 0, title) => {
                        match self.doctype {
                            Doctype::Book => {
                                doc.blocks.0.push(SectionOrBlock::Section(section));
                                *parser = SectionParser::Section(
                                    Default::default(),
                                    0,
                                    title,
                                    Vec::with_capacity(0),
                                );
                                Ok(LineResult::Ok)
                            }
                            _ => Err("level 0 sections can only be used when doctype is book"
                                .to_string()),
                        }
                    }
                    SectionLineKind::SectionEnd(section, l, title) => {
                        doc.blocks.0.push(SectionOrBlock::Section(section));
                        *parser = SectionParser::Section(
                            Default::default(),
                            l,
                            title,
                            Vec::with_capacity(0),
                        );
                        Ok(LineResult::Ok)
                    }
                    SectionLineKind::NestedEnd(block) => {
                        doc.blocks.0.push(block);
                        Ok(LineResult::Ok)
                    }
                    SectionLineKind::EndWithNesting(block, line_kind) => {
                        doc.blocks.0.push(block);
                        Ok(LineResult::Reprocess(line_kind))
                    }
                    SectionLineKind::Reprocess(line_kind) => Ok(LineResult::Reprocess(line_kind)),
                    SectionLineKind::Skip | SectionLineKind::Comment | SectionLineKind::Nest => {
                        Ok(LineResult::Ok)
                    }
                }
            }
        }
    }

    fn finish(self) -> Result<Document, String> {
        match self.state {
            State::Start => {
                if matches!(self.doctype, Doctype::Manpage) {
                    Err("require document title for doctype-manpage".to_string())
                } else {
                    Ok(Document::new_with_header(None))
                }
            }
            State::Header(_, header) => {
                if matches!(self.doctype, Doctype::Manpage)
                    && header
                        .clone()
                        .and_then(|h| h.header)
                        .and_then(|t| t.title)
                        .is_none()
                {
                    Err("require document title for doctype-manpage".to_string())
                } else {
                    Ok(Document::new_with_header(header.as_deref().cloned()))
                }
            }
            State::Body(parser, mut doc) => {
                if let Some(body) = parser.finish() {
                    doc.blocks.0.push(body);
                }
                Ok(*doc)
            }
        }
    }

    pub fn parse_from_asg(text: &'input str) -> Result<Document, Box<dyn Error>> {
        let doc = serde_json::from_str(text)?;

        Ok(doc)
    }
}

#[derive(Default)]
enum State {
    #[default]
    Start,
    Header(HeaderParser, Option<Box<DocumentHeader>>),
    Body(SectionParser, Box<Document>),
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;

    #[test]
    fn line_kind_empty_or_comment() {
        assert_matches!(LineKind::parse(""), LineKind::Empty);
        assert_matches!(
            LineKind::parse("// inline comment"),
            LineKind::CommentMarker
        );
        assert_matches!(
            LineKind::parse("/////"),
            LineKind::CommentDelimiter(x) if x == "/////");
    }

    #[test]
    fn line_kind_section() {
        assert_matches!(
            LineKind::parse("= heading level 0"),
            LineKind::HeadingMarker { level, title }
                if level == 0 && title == "heading level 0");
        assert_matches!(
            LineKind::parse("== heading level 1"),
            LineKind::HeadingMarker { level, title }
                if level == 1 && title == "heading level 1");
        assert_matches!(
            LineKind::parse("=== heading level 2"),
            LineKind::HeadingMarker { level, title }
                if level == 2 && title == "heading level 2");
        assert_matches!(
            LineKind::parse("==== heading level 3"),
            LineKind::HeadingMarker { level, title }
                if level == 3 && title == "heading level 3");
        assert_matches!(
            LineKind::parse("===== heading level 4"),
            LineKind::HeadingMarker { level, title }
                if level == 4 && title == "heading level 4");
        assert_matches!(
            LineKind::parse("====== heading level 5"),
            LineKind::HeadingMarker { level, title }
                if level == 5 && title == "heading level 5");
        assert_matches!(
            LineKind::parse("======= heading level 6"),
            LineKind::HeadingMarker { level, title }
                if level == 6 && title == "heading level 6");
    }

    #[test]
    fn line_kind_unordered_list() {
        assert_matches!(
            LineKind::parse("** unordered list"),
            LineKind::UnorderedListMarker { marker, principal }
                if marker == "**" && principal == "unordered list");
        assert_matches!(
            LineKind::parse("- unordered list"),
            LineKind::UnorderedListMarker { marker, principal }
                if marker == "-" && principal == "unordered list");
    }

    #[test]
    fn line_kind_ordered_list() {
        assert_matches!(
            LineKind::parse("\t\t. ordered list"),
            LineKind::OrderedListMarker { marker, principal }
                if marker == "." && principal == "ordered list");
        assert_matches!(
            LineKind::parse("\t\t... ordered list"),
            LineKind::OrderedListMarker { marker, principal }
                if marker == "..." && principal == "ordered list");
        assert_matches!(
            LineKind::parse("  5. ordered list"),
            LineKind::OffsetOrderedListMarker { offset, principal }
                if offset == 5 && principal == "ordered list");
    }

    #[test]
    fn line_kind_dlist() {
        assert_matches!(
            LineKind::parse(" term::"),
            LineKind::DescriptionListMarker { marker, term, principal: None }
                if marker == "::" && term == "term");
        assert_matches!(
            LineKind::parse("term:: description list"),
            LineKind::DescriptionListMarker { marker, term, principal: Some(principal) }
                if marker == "::" && term == "term" && principal == "description list");
    }

    #[test]
    fn line_kind_callout() {
        assert_matches!(
            LineKind::parse("<.> callout list"),
            LineKind::CalloutListMarker { principal }
                if principal == "callout list");
        assert_matches!(
            LineKind::parse("<3> callout list"),
            LineKind::OffsetCalloutListMarker { offset, principal }
                if offset == 3 && principal == "callout list");
    }

    #[test]
    fn line_kind_block_delimiter() {
        assert_matches!(
            LineKind::parse("===="),
            LineKind::ExampleDelimiter(x) if x == "====");

        assert_matches!(
            LineKind::parse("****"),
            LineKind::SidebarDelimiter(x) if x == "****");

        assert_matches!(
            LineKind::parse("____"),
            LineKind::QuoteDelimiter(x) if x == "____");

        assert_matches!(
            LineKind::parse("----"),
            LineKind::ListingDelimiter(x) if x == "----");

        assert_matches!(
            LineKind::parse("...."),
            LineKind::LiteralDelimiter(x) if x == "....");

        assert_matches!(
            LineKind::parse("++++"),
            LineKind::PassthroughDelimiter(x) if x == "++++");

        assert_matches!(
            LineKind::parse("~~~~"),
            LineKind::OpenDelimiter(x) if x == "~~~~");
        assert_matches!(
            LineKind::parse("--"),
            LineKind::OpenDelimiter(x) if x == "--");
    }
}
