//! Fails when a file under `tests/fixtures` is not valid input or is missing from
//! `tests/fixtures/index.json`. The fixtures hold hostile text on purpose: it is data.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use jsonc_parser::{JsonArray, JsonObject, JsonValue, ParseOptions, parse_to_value};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");
const RULES: [&str; 8] = [
    "R001", "R002", "R003", "R004", "R005", "R006", "R007", "R008",
];

/// Reads a file by its path from the fixture directory, written with forward slashes.
///
/// A fixture writes a zero-width, bidi or tag character as a JSON escape, never as the
/// character itself, so that a person or an agent reading the file sees that it is there.
fn read(path: &str) -> String {
    let text = fs::read_to_string(Path::new(ROOT).join(path))
        .unwrap_or_else(|error| panic!("{path}: {error}"));
    let invisible = |c: &char| {
        matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}'
            | '\u{FEFF}' | '\u{E0000}'..='\u{E007F}')
    };
    if let Some(c) = text.chars().find(invisible) {
        panic!("{path}: U+{:04X} is not written as an escape", c as u32);
    }
    text
}

/// Parses an input file to its root object, allowing only what ADR-0001 says every input
/// file may have beyond JSON: comments and trailing commas.
fn parse<'a>(path: &str, text: &'a str) -> JsonObject<'a> {
    let options = ParseOptions {
        allow_comments: true,
        allow_trailing_commas: true,
        allow_loose_object_property_names: false,
        allow_missing_commas: false,
        allow_single_quoted_strings: false,
        allow_hexadecimal_numbers: false,
        allow_unary_plus_numbers: false,
        allow_bare_decimal_point_numbers: false,
        allow_non_finite_numbers: false,
        allow_extended_string_escapes: false,
    };
    match parse_to_value(text, &options) {
        Ok(Some(JsonValue::Object(root))) => root,
        Ok(_) => panic!("{path}: the root is not an object"),
        Err(error) => panic!("{path}: {error}"),
    }
}

/// The tool names in a saved `tools/list` result: a `tools` array of objects that each
/// have a string `name`, and no `nextCursor`, which would mean the list is cut short.
fn tool_names(path: &str) -> BTreeSet<String> {
    let text = read(path);
    let root = parse(path, &text);
    assert!(
        root.get("nextCursor").is_none(),
        "{path}: has a `nextCursor`"
    );
    let tools = root
        .get_array("tools")
        .unwrap_or_else(|| panic!("{path}: no `tools` array"));
    tools
        .iter()
        .map(|tool| match tool {
            JsonValue::Object(tool) => tool
                .get_string("name")
                .unwrap_or_else(|| panic!("{path}: a tool has no string `name`"))
                .to_string(),
            _ => panic!("{path}: a tool is not an object"),
        })
        .collect()
}

/// The server names in a config: an `mcpServers` object whose entries each have a string
/// `command` or a string `url`.
fn server_names(path: &str) -> BTreeSet<String> {
    let text = read(path);
    let servers = parse(path, &text)
        .take_object("mcpServers")
        .unwrap_or_else(|| panic!("{path}: no `mcpServers` object"));
    servers
        .into_iter()
        .map(|(name, server)| {
            let launch = match &server {
                JsonValue::Object(server) => {
                    server.get_string("command").or(server.get_string("url"))
                }
                _ => None,
            };
            assert!(
                launch.is_some(),
                "{path}: server `{name}` has no string `command` or `url`"
            );
            name.into_owned()
        })
        .collect()
}

fn object<'a>(value: JsonValue<'a>, at: &str) -> JsonObject<'a> {
    match value {
        JsonValue::Object(object) => object,
        _ => panic!("{at}: not an object"),
    }
}

/// A string field of an index entry, which must be present and not blank.
fn text<'a>(entry: &'a JsonObject, key: &str, at: &str) -> &'a str {
    match entry.get_string(key) {
        Some(value) if !value.trim().is_empty() => value,
        _ => panic!("{at}: no `{key}`"),
    }
}

/// An index entry names one tool of the fixture's `tools` file or one server of its `config`.
fn assert_subject(
    entry: &JsonObject,
    tools: &BTreeSet<String>,
    servers: &BTreeSet<String>,
    at: &str,
) {
    match (entry.get_string("tool"), entry.get_string("server")) {
        (Some(tool), None) => assert!(tools.contains(tool.as_ref()), "{at}: no tool `{tool}`"),
        (None, Some(server)) => {
            assert!(
                servers.contains(server.as_ref()),
                "{at}: no server `{server}`"
            )
        }
        _ => panic!("{at}: needs a `tool` or a `server`, not both"),
    }
}

fn files_under(directory: &Path, found: &mut BTreeSet<String>) {
    let entries = fs::read_dir(directory).unwrap_or_else(|error| panic!("{ROOT}: {error}"));
    for entry in entries {
        let path = entry.expect("a directory entry is readable").path();
        if path.is_dir() {
            files_under(&path, found);
        } else {
            let relative = path.strip_prefix(ROOT).expect("the file is under the root");
            let parts: Vec<_> = relative
                .iter()
                .map(|part| part.to_string_lossy().into_owned())
                .collect();
            found.insert(parts.join("/"));
        }
    }
}

#[test]
fn every_fixture_is_valid_input_and_in_the_index() {
    let index_text = read("index.json");
    let mut index = parse("index.json", &index_text);
    let mut indexed = BTreeSet::from(["README.md".to_string(), "index.json".to_string()]);

    for kind in ["flawed", "clean", "reporting"] {
        let fixtures = index
            .take_array(kind)
            .unwrap_or_else(|| panic!("index.json: no `{kind}` array"));
        for fixture in fixtures {
            let mut fixture = object(fixture, kind);
            let at = text(&fixture, "name", kind).to_string();

            // Each file a fixture lists is checked as input here, so an indexed file is a valid one.
            let mut tools = BTreeSet::new();
            let mut servers = BTreeSet::new();
            for key in ["tools", "pinned", "config"] {
                let Some(path) = fixture.get_string(key) else {
                    continue;
                };
                match key {
                    "tools" => tools = tool_names(path),
                    "pinned" => drop(tool_names(path)),
                    _ => servers = server_names(path),
                }
                indexed.insert(path.to_string());
            }
            assert!(
                !tools.is_empty() || !servers.is_empty(),
                "{at}: lists no `tools` or `config` file with an entry in it"
            );

            let flaws = fixture
                .take_array("flaws")
                .map(JsonArray::take_inner)
                .unwrap_or_default();
            assert_eq!(
                flaws.is_empty(),
                kind != "flawed",
                "{at}: a flawed fixture lists its flaws, and no other fixture has one"
            );
            // A reporting fixture claims no rule, so it says what its text holds instead.
            if kind == "reporting" {
                text(&fixture, "holds", &at);
            }
            for flaw in flaws {
                let mut flaw = object(flaw, &at);
                let rule = text(&flaw, "rule", &at);
                assert!(RULES.contains(&rule), "{at}: `{rule}` is not a rule id");
                text(&flaw, "flaw", &at);
                assert_subject(&flaw, &tools, &servers, &at);

                let near_misses = flaw
                    .take_array("near_misses")
                    .map(JsonArray::take_inner)
                    .unwrap_or_default();
                assert!(!near_misses.is_empty(), "{at}: a flaw has no near miss");
                for near_miss in near_misses {
                    let near_miss = object(near_miss, &at);
                    text(&near_miss, "resembles", &at);
                    assert_subject(&near_miss, &tools, &servers, &at);
                }
            }
        }
    }

    let mut on_disk = BTreeSet::new();
    files_under(Path::new(ROOT), &mut on_disk);
    let missing: Vec<_> = on_disk.difference(&indexed).collect();
    assert!(
        missing.is_empty(),
        "not in index.json, or listed under a wrong path: {missing:?}"
    );
}
