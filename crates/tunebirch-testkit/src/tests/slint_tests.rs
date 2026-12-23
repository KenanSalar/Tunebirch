use super::{ElementHead, element_head, head_words, mounted_type, own_binding, own_mounts};

/// The `{` a sample ends on, the block each case asks about.
fn last_open(sample: &str) -> usize {
    sample.rfind('{').unwrap_or_default()
}

#[test]
fn head_words_read_back_to_the_previous_statement_or_block_edge() {
    let samples = [
        "export component Foo inherits Rectangle {",
        "id := Foo {",
        "width: 4px; Foo {",
        "Rectangle { Foo {",
        "Text { } Foo {",
    ];

    let heads: Vec<Vec<&str>> =
        samples.iter().map(|sample| head_words(sample, last_open(sample))).collect();

    assert_eq!(
        heads,
        [
            vec!["export", "component", "Foo", "inherits", "Rectangle"],
            vec!["id", ":=", "Foo"],
            vec!["Foo"],
            vec!["Foo"],
            vec!["Foo"],
        ]
    );
}

#[test]
fn mounted_type_names_the_type_each_mount_spelling_mounts() {
    let samples =
        ["Rectangle {", "label := Text {", "if shown: Image {", "for row in rows: TrackRow {"];

    let types: Vec<Option<&str>> =
        samples.iter().map(|sample| mounted_type(sample, last_open(sample))).collect();

    assert_eq!(types, [Some("Rectangle"), Some("Text"), Some("Image"), Some("TrackRow")]);
}

/// A head read as a mount hands a walk children that aren't there, so an `opacity` beside it
/// reads as drawing through a texture.
#[test]
fn mounted_type_reads_no_type_off_a_block_that_mounts_nothing() {
    let samples = [
        "export component Card inherits Rectangle {",
        "struct Row {",
        "enum Kind {",
        "global Theme {",
        "pure function tint() -> Color {",
        "clicked => {",
        "states [ hover when touch.has-hover : {",
        "animate opacity {",
        "property <Point> origin: {",
    ];

    let misread: Vec<(&str, &str)> = samples
        .iter()
        .filter_map(|sample| Some((*sample, mounted_type(sample, last_open(sample))?)))
        .collect();

    assert!(misread.is_empty(), "read as mounting a type: {misread:?}");
}

#[test]
fn element_head_tells_a_components_root_from_a_mount() {
    let samples = [
        "export component Card inherits Rectangle {",
        "component Bare {",
        "if shown: Card {",
        "struct Row {",
    ];

    let heads: Vec<Option<ElementHead>> =
        samples.iter().map(|sample| element_head(sample, last_open(sample))).collect();

    assert_eq!(
        heads,
        [
            Some(ElementHead::Root { name: "Card", base: Some("Rectangle") }),
            Some(ElementHead::Root { name: "Bare", base: None }),
            Some(ElementHead::Mount("Card")),
            None,
        ]
    );
}

#[test]
fn own_binding_reads_every_spelling_of_a_binding() {
    let bodies = [
        "text: root.title;",
        "text <=> root.title;",
        "text => { root.act(); }",
        "in property <string> text: \"a; b\";",
    ];

    let values: Vec<Option<&str>> = bodies.iter().map(|body| own_binding(body, "text")).collect();

    assert_eq!(
        values,
        [Some("root.title"), Some("root.title"), Some("{ root.act()"), Some("\"a; b\"")]
    );
}

/// Each of these answering would let a control pass on a name it doesn't have.
#[test]
fn own_binding_reads_nothing_off_what_only_looks_like_one() {
    let bodies = [
        "Label { text: root.title; }",
        "tooltip-text: root.title;",
        "label: root.text;",
        "in property <string> text;",
        "label: \"text: a\";",
    ];

    let misread: Vec<(&str, &str)> =
        bodies.iter().filter_map(|body| Some((*body, own_binding(body, "text")?))).collect();

    assert!(misread.is_empty(), "read as binding `text`: {misread:?}");
}

#[test]
fn own_mounts_leaves_out_what_a_child_mounts() {
    let body = "Rectangle { Text { } } clicked => { } Image { }";

    let mounts: Vec<(usize, &str)> = own_mounts(body).collect();

    assert_eq!(mounts, [(10, "Rectangle"), (44, "Image")]);
}
