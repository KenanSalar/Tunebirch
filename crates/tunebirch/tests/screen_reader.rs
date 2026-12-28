//! What a control owes a screen reader and shows nobody else: none of it fails a build or looks
//! wrong on screen.
//!
//! What a control binds is read off its own block, then off the root of the component it mounts and
//! of each one that inherits. What stands round it is read within its file, so a `Text` in a
//! component with no role of its own isn't seen inside the controls that mount it.

use std::collections::BTreeMap;
use std::iter::successors;

use tunebirch_testkit::{
    ElementHead, MIN_SLINT_SOURCES, UI_DIR, block_body, element_head, open_braces, outside_strings,
    own_binding, own_mounts, stripped_sources,
};

/// The roles of what a person operates, against those of an area, a list or a text.
const CONTROLS: [&str; 9] = [
    "button",
    "checkbox",
    "combobox",
    "list-item",
    "radio-button",
    "slider",
    "spinbox",
    "switch",
    "tab",
];

/// The controls Slint's winit backend offers a screen reader focus on (`accesskit.rs`), less the
/// text input, which takes it unaided. A Slint bump can add to them.
const FOCUSABLE: [&str; 7] =
    ["button", "checkbox", "combobox", "list-item", "slider", "spinbox", "tab"];

/// What takes that focus for its host.
const FOCUS_HOLDERS: [&str; 4] = ["FocusStop", "ControlFocus", "GroupFocus", "MenuFocus"];

/// The controls a press does something to. A slider takes steps instead.
const PRESSABLE: [&str; 7] =
    ["button", "checkbox", "combobox", "list-item", "radio-button", "switch", "tab"];

/// The items Slint gives a role unasked.
const READ_UNASKED: [&str; 2] = ["Text", "Image"];

const DROPDOWN: &str = "components/settings/dropdown.slint";

/// A block, and what it inherits or mounts for the rest.
#[derive(Clone, Copy)]
struct Layer<'a> {
    body: &'a str,
    base: Option<&'a str>,
}

struct Element<'a> {
    path: &'a str,
    src: &'a str,
    open: usize,
    head: ElementHead<'a>,
    layer: Layer<'a>,
}

impl<'a> Element<'a> {
    fn at(path: &'a str, src: &'a str, open: usize) -> Option<Self> {
        let head = element_head(src, open)?;
        let base = match head {
            ElementHead::Root { base, .. } => base,
            ElementHead::Mount(kind) => Some(kind),
        };
        let layer = Layer { body: block_body(src, open)?, base };
        Some(Self { path, src, open, head, layer })
    }

    fn is_mount(&self) -> bool {
        matches!(self.head, ElementHead::Mount(_))
    }

    /// The role its own block states, `Some("none")` where it silences itself.
    fn stated_role(&self) -> Option<&'a str> {
        stated_role(self.layer.body)
    }

    fn states_one_of(&self, roles: &[&str]) -> bool {
        self.stated_role().is_some_and(|role| roles.contains(&role))
    }

    fn place(&self) -> String {
        format!("{}:{}", self.path, self.src[..self.open].lines().count())
    }
}

fn stated_role(body: &str) -> Option<&str> {
    own_binding(body, "accessible-role").map(|role| role.trim_prefix("AccessibleRole."))
}

/// Every element of the `.slint` tree, and the components' roots by name.
struct Tree<'a> {
    elements: Vec<Element<'a>>,
    roots: BTreeMap<&'a str, Layer<'a>>,
}

impl<'a> Tree<'a> {
    fn read(sources: &'a [(String, String)]) -> Self {
        let mut elements = Vec::new();
        let mut roots = BTreeMap::new();
        for (path, src) in sources {
            for (open, byte) in outside_strings(src.as_bytes()) {
                if byte != b'{' {
                    continue;
                }
                let Some(element) = Element::at(path, src, open) else { continue };
                if let ElementHead::Root { name, .. } = element.head {
                    roots.insert(name, element.layer);
                }
                elements.push(element);
            }
        }
        Self { elements, roots }
    }

    /// The blocks that make up an element, its own first.
    fn blocks(&self, element: &Element<'a>) -> impl Iterator<Item = &'a str> {
        successors(Some(element.layer), |layer| self.roots.get(layer.base?).copied())
            .map(|layer| layer.body)
    }

    fn role(&self, element: &Element<'a>) -> Option<&'a str> {
        self.blocks(element).find_map(stated_role)
    }

    fn is_control(&self, element: &Element<'a>) -> bool {
        self.role(element).is_some_and(|role| CONTROLS.contains(&role))
    }

    fn binds(&self, element: &Element<'a>, name: &str) -> bool {
        self.blocks(element).any(|body| own_binding(body, name).is_some())
    }

    /// Whether the nearest element with a role written round `element` is a control.
    fn is_inside_a_control(&self, element: &Element<'a>) -> bool {
        open_braces(element.src, element.open)
            .into_iter()
            .rev()
            .filter_map(|open| Element::at(element.path, element.src, open))
            .find(|around| self.role(around).is_some_and(|role| role != "none"))
            .is_some_and(|around| self.is_control(&around))
    }

    /// Whether `control` has a name of its own, or hands its component one of the properties the
    /// component's name is made of. An `IconButton` is named by its tooltip, so one mounted without
    /// a tooltip or a label is a button and nothing more.
    fn is_named(&self, control: &Element<'a>) -> bool {
        let blocks: Vec<&str> = self.blocks(control).collect();
        let named_at = blocks
            .iter()
            .enumerate()
            .find_map(|(at, body)| Some((at, own_binding(body, "accessible-label")?)));
        let Some((at, label)) = named_at else { return false };
        let made_of = root_properties(label);
        at == 0
            || made_of.is_empty()
            || made_of
                .iter()
                .any(|property| blocks[..at].iter().any(|b| own_binding(b, property).is_some()))
    }
}

/// The `x` of every `root.x` in `expression`.
fn root_properties(expression: &str) -> Vec<&str> {
    expression
        .split("root.")
        .skip(1)
        .filter_map(|rest| {
            rest.split(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, '-' | '_')).next()
        })
        .collect()
}

/// Holds `offenders` to exactly the files and counts `exempt` allows, so an entry the tree has
/// outgrown fails as a new offender does.
#[track_caller]
fn assert_only_exempt(offenders: &[&Element], exempt: &[(&str, usize)], why: &str) {
    let mut found = BTreeMap::new();
    for element in offenders {
        *found.entry(element.path).or_insert(0) += 1;
    }
    let places: Vec<String> = offenders.iter().map(|element| element.place()).collect();
    assert_eq!(found, exempt.iter().copied().collect(), "{why}. All of them: {places:#?}");
}

fn sources() -> Vec<(String, String)> {
    stripped_sources(UI_DIR, "slint", MIN_SLINT_SOURCES)
}

/// Narrator moves the keyboard focus to each control its cursor reaches, and Slint hands what the
/// control doesn't take to the next item that does: a filter box, which then gets the shortcuts.
/// First, because that search starts with the control's own children.
#[test]
fn every_control_offered_focus_takes_it_before_anything_inside_it() {
    let sources = sources();
    let tree = Tree::read(&sources);

    let offered: Vec<&Element> =
        tree.elements.iter().filter(|element| element.states_one_of(&FOCUSABLE)).collect();
    let astray: Vec<&Element> = offered
        .iter()
        .copied()
        .filter(|control| {
            !tree.blocks(control).any(|body| {
                own_mounts(body).next().is_some_and(|(_, kind)| FOCUS_HOLDERS.contains(&kind))
            })
        })
        .collect();

    assert!(offered.len() >= 30, "only {} found: the walk went blind", offered.len());
    assert_only_exempt(
        &astray,
        // The box and the value inside it, which share one holder placed after the value.
        &[(DROPDOWN, 2)],
        "a control Slint offers focus on mounts one of `FOCUS_HOLDERS` as its first child",
    );
}

/// The click handler sits on a `TouchArea` a screen reader can't reach.
#[test]
fn every_control_answers_a_screen_readers_press() {
    let sources = sources();
    let tree = Tree::read(&sources);

    let pressable: Vec<&Element> =
        tree.elements.iter().filter(|element| element.states_one_of(&PRESSABLE)).collect();
    let dead: Vec<&Element> = pressable
        .iter()
        .copied()
        .filter(|control| !tree.binds(control, "accessible-action-default"))
        .collect();

    assert!(pressable.len() >= 30, "only {} found: the walk went blind", pressable.len());
    assert_only_exempt(
        &dead,
        &[
            // A group's header, a kept-out file and a skipped line, none of which a click does
            // anything to.
            ("components/dialog/duplicate-row.slint", 1),
            ("components/dialog/kept-out-body.slint", 1),
            ("components/dialog/parametric-import-body.slint", 1),
            // The value, whose press is the box's.
            (DROPDOWN, 1),
        ],
        "what a control's click runs is bound to `accessible-action-default` too",
    );
}

#[test]
fn every_control_is_mounted_with_a_name() {
    let sources = sources();
    let tree = Tree::read(&sources);

    let mounted: Vec<&Element> = tree
        .elements
        .iter()
        .filter(|element| element.is_mount() && tree.is_control(element))
        .collect();
    let nameless: Vec<&Element> =
        mounted.iter().copied().filter(|control| !tree.is_named(control)).collect();

    assert!(mounted.len() >= 150, "only {} found: the walk went blind", mounted.len());
    assert_only_exempt(
        &nameless,
        // The value, a `Text`, which Slint names by its own string.
        &[(DROPDOWN, 1)],
        "a control is read by its kind alone without an `accessible-label`, or the property its \
         component makes one from",
    );
}

/// A text field or a list names itself through `spoken-label`, the item that carries the role
/// being inside the component.
#[test]
fn every_field_and_list_that_takes_a_spoken_label_is_given_one() {
    let sources = sources();
    let tree = Tree::read(&sources);

    let taking: Vec<&Element> = tree
        .elements
        .iter()
        .filter(|element| element.is_mount())
        .filter(|element| {
            tree.blocks(element).any(|body| body.contains("property <string> spoken-label"))
        })
        .collect();
    let nameless: Vec<&Element> =
        taking.iter().copied().filter(|element| !tree.binds(element, "spoken-label")).collect();

    assert!(taking.len() >= 15, "only {} found: the walk went blind", taking.len());
    assert_only_exempt(&nameless, &[], "a `spoken-label` with no default is bound at the mount");
}

/// A control says its own text in its name, so one left readable inside it is read twice.
#[test]
fn no_text_or_picture_inside_a_control_is_read_on_its_own() {
    let sources = sources();
    let tree = Tree::read(&sources);

    let inside: Vec<&Element> = tree
        .elements
        .iter()
        .filter(|element| {
            matches!(element.head, ElementHead::Mount(kind) if READ_UNASKED.contains(&kind))
        })
        .filter(|element| tree.is_inside_a_control(element))
        .collect();
    let loud: Vec<&Element> =
        inside.iter().copied().filter(|element| element.stated_role() != Some("none")).collect();

    assert!(inside.len() >= 40, "only {} found: the walk went blind", inside.len());
    assert_only_exempt(
        &loud,
        &[
            // Orca reads a combo box's value off its one selected child.
            (DROPDOWN, 1),
            // The readout, a slider's spoken value being a bare number with no unit.
            ("components/settings/setting-slider.slint", 1),
        ],
        "a `Text` or an `Image` inside a control takes `accessible-role: none`",
    );
}
