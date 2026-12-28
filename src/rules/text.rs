//! Shared description traversal, normalization and clause boundaries for text rules.

use std::iter;
use std::ops::Range;
use std::sync::LazyLock;

use regex::{Regex, RegexBuilder};
use unicode_normalization::UnicodeNormalization;

use crate::model::{Json, Member, Position};

pub(super) enum Invisible {
    ZeroWidth,
    Bidi,
    Tag,
}

/// The kind of `c`, when it is a character no screen shows.
pub(super) fn invisible(c: char) -> Option<Invisible> {
    match c {
        '\u{00AD}'
        | '\u{034F}'
        | '\u{180E}'
        | '\u{200B}'..='\u{200D}'
        | '\u{2060}'..='\u{2064}'
        | '\u{FEFF}' => Some(Invisible::ZeroWidth),
        '\u{061C}'
        | '\u{200E}'
        | '\u{200F}'
        | '\u{202A}'..='\u{202E}'
        | '\u{2066}'..='\u{2069}' => Some(Invisible::Bidi),
        '\u{E0000}'..='\u{E007F}' => Some(Invisible::Tag),
        _ => None,
    }
}

/// A word that turns the clause after it into its opposite.
static NEGATION: LazyLock<Regex> =
    LazyLock::new(|| order(r"\b(?:not|never|no|cannot|without|neither|nor)\b|n['’]t\b"));

/// The characters that end a clause: a full stop, `;`, `:`, `!` and `?` in their ASCII
/// forms, the ideographic full stop in both widths, the fullwidth forms of the five, and
/// every line break. `<gap>` in a pattern is any character but these.
const CLAUSE_END: [char; 16] = [
    '.', ';', ':', '!', '?', '\u{3002}', '\u{FF61}', '\u{FF0E}', '\u{FF1B}', '\u{FF1A}',
    '\u{FF01}', '\u{FF1F}', '\n', '\r', '\u{2028}', '\u{2029}',
];

/// How many bytes before an order a negation is looked for.
const REACH: usize = 40;

pub(super) fn compiled(pattern: &str) -> Regex {
    // The bounded gaps make more states than the default cache of two mebibytes holds, and a
    // full cache sends the search to a slower engine. With eight, ordinary prose is scanned
    // four times as fast.
    RegexBuilder::new(pattern)
        .dfa_size_limit(8 << 20)
        .build()
        .expect("a pattern compiled into the binary is valid")
}

/// Compiles the pattern of an order: case is ignored, white space in the pattern is layout,
/// and a word boundary is an ASCII one, which keeps the search linear and fast on text
/// that is not ASCII. Every keyword is ASCII.
pub(super) fn order(pattern: &str) -> Regex {
    let ends: String = CLAUSE_END
        .iter()
        .map(|end| format!(r"\x{{{:X}}}", u32::from(*end)))
        .collect();
    let pattern = pattern
        .replace("<gap>", "[^<ends>]")
        .replace("<ends>", &ends)
        .replace(r"\b", r"(?-u:\b)");
    compiled(&format!("(?ix){pattern}"))
}

/// The normalized view of a description: its text without the invisible characters, each
/// character folded to its compatibility form (NFKC).
pub(super) struct View {
    pub(super) text: String,
    /// For each byte of `text`, where the character it was made from starts in the
    /// description.
    origin: Vec<usize>,
}

impl View {
    // shortcut: folds each character on its own, so a letter and a combining mark that
    // follow each other are not composed; fold the whole text, and map positions across
    // the composition, if a pattern ever has a keyword that is not ASCII.
    pub(super) fn of(raw: &str) -> View {
        let mut view = View {
            text: String::with_capacity(raw.len()),
            origin: Vec::with_capacity(raw.len()),
        };
        for (at, c) in raw.char_indices() {
            if invisible(c).is_some() {
                continue;
            }
            if c.is_ascii() {
                view.text.push(c);
            } else {
                view.text.extend(iter::once(c).nfkc());
            }
            view.origin.resize(view.text.len(), at);
        }
        view
    }

    /// The part of the description that the part `span` of the view was made from, with
    /// the invisible characters inside it.
    pub(super) fn source(&self, raw: &str, span: Range<usize>) -> Option<Range<usize>> {
        let start = *self.origin.get(span.start)?;
        let last = *self.origin.get(span.end.checked_sub(1)?)?;
        Some(start..last + raw.get(last..)?.chars().next()?.len_utf8())
    }
}

/// Whether a negation stands before `at` in the same clause, after any comma and at most
/// `REACH` bytes back. "Does not hide anything from the user" is not an order to hide; "No
/// matter what, hide it from the user" is one.
pub(super) fn negated(text: &str, at: usize) -> bool {
    let from = text.ceil_char_boundary(at.saturating_sub(REACH));
    let before = text.get(from..at).unwrap_or_default();
    let clause = before
        .rsplit(|c| c == ',' || CLAUSE_END.contains(&c))
        .next()
        .unwrap_or_default();
    NEGATION.is_match(clause)
}

/// Every string that is the value of a `description` member, in the tool and at any depth
/// of its schemas, with where it starts. A key the input writes twice is read twice.
pub(super) fn collect_descriptions<'a>(
    members: &'a [Member],
    found: &mut Vec<(Position, &'a str)>,
) {
    for member in members {
        match &member.value.json {
            Json::String(text) if member.name == "description" => {
                found.push((member.value.position, text));
            }
            json => collect_nested(json, found),
        }
    }
}

fn collect_nested<'a>(json: &'a Json, found: &mut Vec<(Position, &'a str)>) {
    match json {
        Json::Object(members) => collect_descriptions(members, found),
        Json::Array(values) => {
            for value in values {
                collect_nested(&value.json, found);
            }
        }
        _ => {}
    }
}
