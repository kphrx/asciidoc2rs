use asciidoc2rs::asg::block::{
    Author, Block, Dlist, DlistItem, Document, LeafBlock, LeafBody, List, ListBody, ListItem,
    NonSectionBlockBody, ParentBlock, ParentBody, SectionOrBlock, TitleAndAuthors,
};
use asciidoc2rs::asg::{Inline, InlineLiteral, Inlines, LiteralValue};
use asciidoc2rs::Parser;
use std::assert_matches;
use std::collections::HashMap;

fn parse(text: &'static str) -> Result<Document, String> {
    let parser = Parser::new(text);

    let document = parser.parse_to_asg()?;

    Ok(document)
}

#[test]
fn document_header() {
    let document = parse("// this comment line is ignored\n= Document Title\nKismet R. Lee <kismet@asciidoctor.org>\n:description: The document's description.\n:sectanchors:\n:url-repo: https://my-git-repo.com\n\nThe document body starts here.").unwrap();

    assert_matches!(
        document.header.as_ref().map(|h| h.header.clone()),
        Some(Some(TitleAndAuthors {
            title: Some(Inlines(i)),
            authors: Some(a),
            ..
        })) if matches!(
                i.as_slice(),
                [Inline::Literal(InlineLiteral::Text(LiteralValue { value: title, .. }))]
                    if title == "Document Title")
            && matches!(
                a.as_slice(),
                [Author { fullname: Some(fullname), address: Some(address), .. }]
                    if fullname == "Kismet R. Lee"
                    && address == "kismet@asciidoctor.org")
    );
    let mut attrs = HashMap::new();
    attrs.insert(
        "description".to_owned(),
        Some("The document's description.".to_owned()),
    );
    attrs.insert("sectanchors".to_owned(), Some("".to_owned()));
    attrs.insert(
        "url-repo".to_owned(),
        Some("https://my-git-repo.com".to_owned()),
    );
    assert_eq!(Some(attrs), document.header.map(|h| h.attributes));
    assert_eq!(1, document.blocks.0.len());
}

#[test]
#[should_panic]
fn illegal_level0_section_block() {
    parse("= Document Title\n\n= Illegal Level 0 Section (violates rule #1)\n\n== First Section")
        .unwrap();
}

#[test]
fn revision_line() {
    let document =
        parse("= The Intrepid Chronicles\nKismet Lee\n2.9, October 31, 2021: Fall incarnation")
            .unwrap();

    assert_matches!(
        document.header.as_ref().map(|h| h.header.clone()),
        Some(Some(TitleAndAuthors {
            title: Some(Inlines(i)),
            authors: Some(a),
            ..
        })) if matches!(
                i.as_slice(),
                [Inline::Literal(InlineLiteral::Text(LiteralValue { value: title, .. }))]
                    if title == "The Intrepid Chronicles")
            && matches!(a.as_slice(), [Author { fullname: Some(fullname), .. }]
                if fullname == "Kismet Lee")
    );
    let mut attrs = HashMap::new();
    attrs.insert("revnumber".to_owned(), Some("2.9".to_owned()));
    attrs.insert("revdate".to_owned(), Some("October 31, 2021".to_owned()));
    attrs.insert("revremark".to_owned(), Some("Fall incarnation".to_owned()));
    assert_eq!(Some(attrs), document.header.map(|h| h.attributes));
}

#[test]
fn number_only_revision_line() {
    let document = parse("= The Intrepid Chronicles\nKismet Lee\nv7.5").unwrap();

    assert_matches!(
        document.header.as_ref().map(|h| h.header.clone()),
        Some(Some(TitleAndAuthors {
            title: Some(Inlines(i)),
            authors: Some(a),
            ..
        })) if matches!(
                i.as_slice(),
                [Inline::Literal(InlineLiteral::Text(LiteralValue { value: title, .. }))]
                    if title == "The Intrepid Chronicles")
            && matches!(a.as_slice(), [Author { fullname: Some(fullname), .. }]
                if fullname == "Kismet Lee")
    );
    let mut attrs = HashMap::new();
    attrs.insert("revnumber".to_owned(), Some("7.5".to_owned()));
    assert_eq!(Some(attrs), document.header.map(|h| h.attributes));
}

#[test]
fn trim_prefix_char_revision_line() {
    let document =
        parse("= The Intrepid Chronicles\nKismet Lee\nLPR55, {docdate}: A Special ⚄ Edition")
            .unwrap();

    assert_matches!(
        document.header.as_ref().map(|h| h.header.clone()),
        Some(Some(TitleAndAuthors {
            title: Some(Inlines(i)),
            authors: Some(a),
            ..
        })) if matches!(
                i.as_slice(),
                [Inline::Literal(InlineLiteral::Text(LiteralValue { value: title, .. }))]
                    if title == "The Intrepid Chronicles")
            && matches!(a.as_slice(), [Author { fullname: Some(fullname), .. }]
                if fullname == "Kismet Lee")
    );
    let mut attrs = HashMap::new();
    attrs.insert("revnumber".to_owned(), Some("55".to_owned()));
    attrs.insert("revdate".to_owned(), Some("{docdate}".to_owned()));
    attrs.insert(
        "revremark".to_owned(),
        Some("A Special ⚄ Edition".to_owned()),
    );
    assert_eq!(Some(attrs), document.header.map(|h| h.attributes));
}

#[test]
fn paragraph_blocks() {
    let document = parse("Paragraphs don't require any special markup in AsciiDoc.\nA paragraph is just one or more lines of consecutive text.\n\nTo begin a new paragraph, separate it by at least one empty line from the previous paragraph or block.").unwrap();

    assert_eq!(2, document.blocks.0.len());
}

#[test]
fn section_block() {
    let document = parse("== Level 1 Section Title\n\n=== Level 2 Section Title\n\n==== Level 3 Section Title\n\n===== Level 4 Section Title\n\n====== Level 5 Section Title\n\n== Another Level 1 Section Title").unwrap();

    assert_eq!(2, document.blocks.0.len());

    let Some(SectionOrBlock::Section(level1_section)) = document.blocks.0.first() else {
        panic!("cannot call");
    };
    assert_matches!(
        level1_section.title,
        Inlines(ref inlines)
            if matches!(
                inlines.as_slice(),
                [Inline::Literal(InlineLiteral::Text(LiteralValue { value, .. }))]
                    if value == "Level 1 Section Title")
    );
    assert_eq!(1, level1_section.blocks.0.len());
    let Some(SectionOrBlock::Section(level2_section)) = level1_section.blocks.0.first() else {
        panic!("cannot call");
    };
    assert_matches!(
        level2_section.title,
        Inlines(ref inlines)
            if matches!(
                inlines.as_slice(),
                [Inline::Literal(InlineLiteral::Text(LiteralValue { value, .. }))]
                    if value == "Level 2 Section Title")
    );
    assert_eq!(1, level2_section.blocks.0.len());
    let Some(SectionOrBlock::Section(level3_section)) = level2_section.blocks.0.first() else {
        panic!("cannot call");
    };
    assert_matches!(
        level3_section.title,
        Inlines(ref inlines)
            if matches!(
                inlines.as_slice(),
                [Inline::Literal(InlineLiteral::Text(LiteralValue { value, .. }))]
                    if value == "Level 3 Section Title")
    );
    assert_eq!(1, level3_section.blocks.0.len());
    let Some(SectionOrBlock::Section(level4_section)) = level3_section.blocks.0.first() else {
        panic!("cannot call");
    };
    assert_matches!(
        level4_section.title,
        Inlines(ref inlines)
            if matches!(
                inlines.as_slice(),
                [Inline::Literal(InlineLiteral::Text(LiteralValue { value, .. }))]
                    if value == "Level 4 Section Title")
    );
    assert_eq!(1, level4_section.blocks.0.len());
    let Some(SectionOrBlock::Section(level5_section)) = level4_section.blocks.0.first() else {
        panic!("cannot call");
    };
    assert_matches!(
        level5_section.title,
        Inlines(ref inlines)
            if matches!(
                inlines.as_slice(),
                [Inline::Literal(InlineLiteral::Text(LiteralValue { value, .. }))]
                    if value == "Level 5 Section Title")
    );
    assert_eq!(0, level5_section.blocks.0.len());

    let Some(SectionOrBlock::Section(another_level1_section)) = document.blocks.0.last() else {
        panic!("cannot call");
    };
    assert_matches!(
        another_level1_section.title,
        Inlines(ref inlines)
            if matches!(
                inlines.as_slice(),
                [Inline::Literal(InlineLiteral::Text(LiteralValue { value, .. }))]
                    if value == "Another Level 1 Section Title")
    );
    assert_eq!(0, another_level1_section.blocks.0.len());
}

#[test]
fn nested_section_block() {
    let document = parse("== First Section\n\nContent of first section\n\n=== Nested Section\n\nContent of nested section\n\n== Second Section\n\nContent of second section").unwrap();

    assert_eq!(2, document.blocks.0.len());

    let Some(SectionOrBlock::Section(first_section)) = document.blocks.0.first() else {
        panic!("cannot call");
    };
    assert_matches!(
        first_section.title,
        Inlines(ref inlines)
            if matches!(
                inlines.as_slice(),
                [Inline::Literal(InlineLiteral::Text(LiteralValue { value, .. }))]
                    if value == "First Section")
    );
    assert_eq!(2, first_section.blocks.0.len());
    let Some(SectionOrBlock::Block(b)) = first_section.blocks.0.first() else {
        panic!("cannot call");
    };
    let Block::Leaf(LeafBlock::Paragraph(ref content_of_first_section)) = **b else {
        panic!("cannot call");
    };
    assert_matches!(
        content_of_first_section.inlines,
        Inlines(ref inlines)
            if matches!(
                inlines.as_slice(),
                [Inline::Literal(InlineLiteral::Text(LiteralValue { value, .. }))]
                    if value == "Content of first section")
    );

    let Some(SectionOrBlock::Section(nested_section)) = first_section.blocks.0.last() else {
        panic!("cannot call");
    };
    assert_matches!(
        nested_section.title,
        Inlines(ref inlines)
            if matches!(
                inlines.as_slice(),
                [Inline::Literal(InlineLiteral::Text(LiteralValue { value, .. }))]
                    if value == "Nested Section")
    );
    assert_eq!(1, nested_section.blocks.0.len());
    let Some(SectionOrBlock::Block(b)) = nested_section.blocks.0.first() else {
        panic!("cannot call");
    };
    let Block::Leaf(LeafBlock::Paragraph(ref content_of_nested_section)) = **b else {
        panic!("cannot call");
    };
    assert_matches!(
        content_of_nested_section.inlines,
        Inlines(ref inlines)
            if matches!(
                inlines.as_slice(),
                [Inline::Literal(InlineLiteral::Text(LiteralValue { value, .. }))]
                    if value == "Content of nested section")
    );

    let Some(SectionOrBlock::Section(second_section)) = document.blocks.0.last() else {
        panic!("cannot call");
    };
    assert_matches!(
        second_section.title,
        Inlines(ref inlines)
            if matches!(
                inlines.as_slice(),
                [Inline::Literal(InlineLiteral::Text(LiteralValue { value, .. }))]
                    if value == "Second Section")
    );
    assert_eq!(1, second_section.blocks.0.len());
    let Some(SectionOrBlock::Block(b)) = second_section.blocks.0.first() else {
        panic!("cannot call");
    };
    let Block::Leaf(LeafBlock::Paragraph(ref content_of_second_section)) = **b else {
        panic!("cannot call");
    };
    assert_matches!(
        content_of_second_section.inlines,
        Inlines(ref inlines)
            if matches!(
                inlines.as_slice(),
                [Inline::Literal(InlineLiteral::Text(LiteralValue { value, .. }))]
                    if value == "Content of second section")
    );
}

#[test]
#[should_panic]
fn illegal_level_skipped_section_block() {
    parse("== First Section\n\n==== Illegal Nested Section (violates rule #2)").unwrap();
}

#[test]
fn unordered_list() {
    let document = parse("* item 1\n* item 2\n  * item 3").unwrap();

    let Some(SectionOrBlock::Block(b)) = document.blocks.0.first() else {
        panic!("cannot call");
    };
    let Block::List(List::Unordered(ListBody {
        ref marker,
        ref items,
        ..
    })) = **b
    else {
        panic!("cannot call");
    };

    assert_eq!("*", marker);

    assert_eq!(3, items.len());
    let items = &mut items.clone().into_iter();

    assert_matches!(
        items.next(),
        Some(ListItem { principal: Inlines(inlines), .. })
            if matches!(
                inlines.as_slice(),
                [Inline::Literal(InlineLiteral::Text(LiteralValue { value, .. }))]
                    if value == "item 1")
    );
    assert_matches!(
        items.next(),
        Some(ListItem { principal: Inlines(inlines), .. })
            if matches!(
                inlines.as_slice(),
                [Inline::Literal(InlineLiteral::Text(LiteralValue { value, .. }))]
                    if value == "item 2")
    );
    assert_matches!(
        items.next(),
        Some(ListItem { principal: Inlines(inlines), .. })
            if matches!(
                inlines.as_slice(),
                [Inline::Literal(InlineLiteral::Text(LiteralValue { value, .. }))]
                    if value == "item 3")
    );
}

#[test]
fn description_list() {
    let document =
        parse("term 1:: description 1\nterm 2::  description 2\nterm 3::\n    description 3-4")
            .unwrap();

    let Some(SectionOrBlock::Block(b)) = document.blocks.0.first() else {
        panic!("cannot call");
    };
    let Block::Dlist(Dlist {
        ref marker,
        ref items,
        ..
    }) = **b
    else {
        panic!("cannot call");
    };

    assert_eq!("::", marker);

    assert_eq!(3, items.len());
    let items = &mut items.clone().into_iter();

    assert_matches!(
        items.next(),
        Some(DlistItem { principal: Some(Inlines(inlines)), .. })
            if matches!(
                inlines.as_slice(),
                [Inline::Literal(InlineLiteral::Text(LiteralValue { value, .. }))]
                    if value == "description 1")
    );
    assert_matches!(
        items.next(),
        Some(DlistItem { principal: Some(Inlines(inlines)), .. })
            if matches!(
                inlines.as_slice(),
                [Inline::Literal(InlineLiteral::Text(LiteralValue { value, .. }))]
                    if value == "description 2")
    );
    // NOTE: trim prefix space?
    assert_matches!(
        items.next(),
        Some(DlistItem { principal: Some(Inlines(inlines)), .. })
            if matches!(
                inlines.as_slice(),
                [Inline::Literal(InlineLiteral::Text(LiteralValue { value, .. }))]
                    if value == "    description 3-4")
    );
}

#[test]
fn list_continuation_attach_paragraph() {
    let document = parse(
        "* The header in AsciiDoc must start with a document title.\n+\nThe header is optional.",
    )
    .unwrap();

    let Some(SectionOrBlock::Block(b)) = document.blocks.0.first() else {
        panic!("cannot call");
    };
    let Block::List(List::Unordered(ListBody {
        ref marker,
        ref items,
        ..
    })) = **b
    else {
        panic!("cannot call");
    };

    assert_eq!("*", marker);

    assert_eq!(1, items.len());
    let items = &mut items.clone().into_iter();

    assert_matches!(
        items.next(),
        Some(ListItem { principal: Inlines(inlines), blocks: Some(NonSectionBlockBody(blocks)), .. })
            if matches!(
                inlines.as_slice(),
                [Inline::Literal(InlineLiteral::Text(LiteralValue { value, .. }))]
                    if value == "The header in AsciiDoc must start with a document title."
            )
            && matches!(
                blocks.as_slice(),
                [Block::Leaf(LeafBlock::Paragraph(LeafBody { inlines: Inlines(i), .. }))]
                    if matches!(
                        i.as_slice(),
                        [Inline::Literal(InlineLiteral::Text(LiteralValue { value, .. }))]
                            if value == "The header is optional."
                    )
            )
    );
}

#[test]
fn list_continuation_attach_paragraph_to_parent() {
    let document = parse(
        "* parent list item\n** child list item\n\n+\nparagraph attached to parent list item",
    )
    .unwrap();

    let Some(SectionOrBlock::Block(b)) = document.blocks.0.first() else {
        panic!("cannot call");
    };
    let Block::List(List::Unordered(ListBody {
        ref marker,
        ref items,
        ..
    })) = **b
    else {
        panic!("cannot call");
    };

    assert_eq!("*", marker);

    assert_eq!(1, items.len());
    let items = &mut items.clone().into_iter();

    assert_matches!(
        items.next(),
        Some(ListItem { principal: Inlines(inlines), blocks: Some(NonSectionBlockBody(blocks)), .. })
            if matches!(
                inlines.as_slice(),
                [Inline::Literal(InlineLiteral::Text(LiteralValue { value, .. }))]
                    if value == "parent list item"
            )
            && matches!(
                blocks.as_slice(),
                [
                    Block::List(List::Unordered(ListBody { marker: cm, items: ci, .. })),
                    Block::Leaf(LeafBlock::Paragraph(LeafBody { inlines: Inlines(i), .. })),
                ]
                    if cm == "**" && ci.len() == 1
                    && matches!(
                        ci.clone().into_iter().next(),
                        Some(ListItem { principal: Inlines(cp), .. })
                            if matches!(
                                cp.as_slice(),
                                [Inline::Literal(InlineLiteral::Text(LiteralValue { value, .. }))]
                                    if value == "child list item"
                            )
                    )
                    && matches!(
                        i.as_slice(),
                        [Inline::Literal(InlineLiteral::Text(LiteralValue { value, .. }))]
                            if value == "paragraph attached to parent list item"
                    )
            )
    );
}

#[test]
fn list_end_delimiter() {
    let document = parse("* parent list item\n** child list item\n\n====\nThe book hit the floor with a *thud*.\n\nHe could hear doves *cooing* in the pine trees`' branches.\n====",).unwrap();

    let blocks = &mut document.blocks.0.into_iter();
    assert_eq!(2, blocks.len());

    let Some(SectionOrBlock::Block(first_block)) = blocks.next() else {
        panic!("cannot call");
    };
    assert_matches!(
        *first_block,
        Block::List(List::Unordered(ListBody { marker, items, .. }))
            if marker == "*" && items.len() == 1
            && matches!(
                items.clone().into_iter().next(),
                Some(ListItem { principal: Inlines(inlines), blocks: Some(NonSectionBlockBody(list_blocks)), .. })
                    if matches!(
                        inlines.as_slice(),
                        [Inline::Literal(InlineLiteral::Text(LiteralValue { value, .. }))]
                            if value == "parent list item"
                            && matches!(
                                list_blocks.as_slice(),
                                [Block::List(List::Unordered(ListBody { marker: cm, items: ci, .. }))]
                                    if cm == "**" && ci.len() == 1
                                    && matches!(
                                        ci.clone().into_iter().next(),
                                        Some(ListItem { principal: Inlines(cp),  .. })
                                            if matches!(
                                                cp.as_slice(),
                                                [Inline::Literal(InlineLiteral::Text(LiteralValue { value: cv, .. }))]
                                                    if cv == "child list item"
                                            )
                                    )
                            )
                    )
            )
    );

    let Some(SectionOrBlock::Block(second_block)) = blocks.next() else {
        panic!("cannot call");
    };
    assert_matches!(
        *second_block,
        Block::Parent(ParentBlock::Example(ParentBody { delimiter, blocks: NonSectionBlockBody(example_blocks), .. }))
            if delimiter == "===="
            && matches!(
                example_blocks.as_slice(),
                [
                    Block::Leaf(LeafBlock::Paragraph(LeafBody { inlines: Inlines(first_paragraph), .. })),
                    Block::Leaf(LeafBlock::Paragraph(LeafBody { inlines: Inlines(second_paragraph), .. }))
                ]
                    if matches!(
                        first_paragraph.as_slice(),
                        [Inline::Literal(InlineLiteral::Text(LiteralValue { value, .. }))]
                            if value == "The book hit the floor with a *thud*."
                    )
                    && matches!(
                        second_paragraph.as_slice(),
                        [Inline::Literal(InlineLiteral::Text(LiteralValue { value, .. }))]
                            if value == "He could hear doves *cooing* in the pine trees`' branches."
                    )
            )
    );
}
