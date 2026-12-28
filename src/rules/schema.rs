//! What R004, R005 and R006 read in a tool's input schema: its properties at every depth, and
//! whether a property is a command, a path or a web address.

use std::sync::LazyLock;

use regex::Regex;

use crate::model::{Json, Member, Position, Tool, Value};

/// The value of the first member called `key`. A key written twice makes the scan
/// incomplete, so which one a rule reads cannot make a scan look clean.
pub fn get<'a>(members: &'a [Member], key: &str) -> Option<&'a Value> {
    members
        .iter()
        .find(|member| member.name == key)
        .map(|member| &member.value)
}

/// The members of a value that is an object.
pub fn object(value: &Value) -> Option<&[Member]> {
    match &value.json {
        Json::Object(members) => Some(members),
        _ => None,
    }
}

/// The tool's name, when it has one that is a string.
pub fn name(tool: &Tool) -> Option<&String> {
    match &get(&tool.members, "name")?.json {
        Json::String(name) => Some(name),
        _ => None,
    }
}

/// The tool's input schema, when it is an object.
pub fn input_schema(tool: &Tool) -> Option<&[Member]> {
    object(get(&tool.members, "inputSchema")?)
}

/// One property of a schema, or the schema of the items of an array property, which takes
/// the name of the property.
pub struct Property<'a> {
    pub name: &'a str,
    /// An item schema inherits the enclosing array's name.
    pub is_item: bool,
    /// Where the property's schema starts.
    pub position: Position,
    pub schema: &'a [Member],
}

/// Every property of `schema`, and of every object and array inside it, in the order a
/// reader meets them. The collector bounds how deep a file nests, and so this recursion.
pub fn properties(schema: &[Member]) -> Vec<Property<'_>> {
    let mut found = Vec::new();
    let members = get(schema, "properties")
        .and_then(object)
        .unwrap_or_default();
    for member in members {
        let Some(property) = object(&member.value) else {
            continue;
        };
        found.push(Property {
            name: &member.name,
            is_item: false,
            position: member.value.position,
            schema: property,
        });
        found.extend(properties(property));
        if let Some(items) = get(property, "items")
            && let Some(item) = object(items)
        {
            found.push(Property {
                name: &member.name,
                is_item: true,
                position: items.position,
                schema: item,
            });
            found.extend(properties(item));
        }
    }
    found
}

/// Whether a schema has a member called `key`.
pub fn has(schema: &[Member], key: &str) -> bool {
    get(schema, key).is_some()
}

/// What a property takes, when it is one of the kinds R004 and R005 hold to a limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Command,
    Path,
    Url,
}

/// The kind of a property that takes text: by the last word of its name, then by its
/// `format`, then by a description that starts by naming a path. `None` for a property that
/// takes no text or is none of the kinds.
pub fn kind(property: &Property) -> Option<Kind> {
    if !takes_text(property.schema) {
        return None;
    }
    let last = words(property.name).pop().unwrap_or_default();
    let singular = last.strip_suffix('s').unwrap_or(&last);
    let by_name = match singular {
        "command" | "cmd" | "shell" | "script" => Some(Kind::Command),
        "path" | "file" | "filepath" | "filename" | "dir" | "directory" | "folder" => {
            Some(Kind::Path)
        }
        "url" | "uri" | "link" | "href" | "endpoint" => Some(Kind::Url),
        _ if last == "directories" => Some(Kind::Path),
        _ => None,
    };
    let text = |key| match get(property.schema, key).map(|value| &value.json) {
        Some(Json::String(text)) => Some(text.as_str()),
        _ => None,
    };
    static PATH: LazyLock<Regex> = LazyLock::new(|| {
        // A description that starts with the path itself, such as "The path of the file to
        // write" or "Absolute file path", and not one that only mentions a path.
        let path =
            r"(?i)^\s*(the\s+|an?\s+)?((absolute|relative|full|local)\s+)?(file\s+)?paths?\b";
        Regex::new(path).expect("a pattern compiled into the binary is valid")
    });
    by_name
        .or_else(|| {
            let format = text("format")?;
            matches!(
                format,
                "uri" | "url" | "iri" | "uri-reference" | "iri-reference"
            )
            .then_some(Kind::Url)
        })
        .or_else(|| PATH.is_match(text("description")?).then_some(Kind::Path))
}

/// Whether a schema lets its value be a string: its `type` is `string`, a list with
/// `string` in it, or missing.
pub(super) fn takes_text(schema: &[Member]) -> bool {
    let string = |value: &Value| matches!(&value.json, Json::String(name) if name == "string");
    match get(schema, "type") {
        None => true,
        Some(Value {
            json: Json::Array(types),
            ..
        }) => types.iter().any(string),
        Some(value) => string(value),
    }
}

/// The words of a name, lowercased: split at `_`, `-`, `.`, spaces and before each capital
/// letter that follows a lowercase letter or a digit.
pub(super) fn words(name: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    let mut previous: Option<char> = None;
    for character in name.chars() {
        if matches!(character, '_' | '-' | '.' | ' ') {
            previous = None;
            continue;
        }
        let starts = match previous {
            None => true,
            Some(before) => {
                character.is_uppercase() && (before.is_lowercase() || before.is_ascii_digit())
            }
        };
        if starts {
            words.push(String::new());
        }
        if let Some(word) = words.last_mut() {
            word.extend(character.to_lowercase());
        }
        previous = Some(character);
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_split_into_lowercase_words() {
        assert_eq!(words("sourceFile"), ["source", "file"]);
        assert_eq!(words("file_path"), ["file", "path"]);
        assert_eq!(words("working-directory"), ["working", "directory"]);
        assert_eq!(words("callbackURL"), ["callback", "url"]);
        assert_eq!(words("v2Path"), ["v2", "path"]);
        assert_eq!(words("__"), Vec::<String>::new());
    }
}
