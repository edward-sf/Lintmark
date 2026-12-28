//! The normalized model: what the collector builds, and all that the rule engine and the
//! reporters read. It is plain data. Every string in it that came from an input is hostile
//! text, and a reporter escapes it before writing it.

use std::path::PathBuf;

/// Everything one scan collected.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Model {
    /// The servers, in the order their inputs were given.
    pub servers: Vec<Server>,
    /// Every reason the scan is incomplete. A scan is complete only when this is empty.
    pub incomplete: Vec<Incomplete>,
}

impl Model {
    /// Include every server and every collection failure, in input order.
    pub fn append(&mut self, input: Model) {
        self.servers.extend(input.servers);
        self.incomplete.extend(input.incomplete);
    }
}

/// One server.
#[derive(Debug, PartialEq, Eq)]
pub struct Server {
    /// The name the server was given with.
    pub name: String,
    /// The tool definitions collected for the server, or `None` when none were: a server
    /// that declares no tools has `Some` with an empty list.
    pub definitions: Option<Definitions>,
}

/// The tool definitions a server declares.
#[derive(Debug, PartialEq, Eq)]
pub struct Definitions {
    /// The file they were read from, as it was given.
    pub path: PathBuf,
    /// The tools, in file order.
    pub tools: Vec<Tool>,
}

/// One tool: the whole object the server declared.
#[derive(Debug, PartialEq, Eq)]
pub struct Tool {
    /// Where the object starts.
    pub position: Position,
    /// Every member of the object, in file order. A key the file writes twice is here twice.
    pub members: Vec<Member>,
}

/// One member of an object. Names are not unique: a duplicate key is kept, never resolved.
#[derive(Debug, PartialEq, Eq)]
pub struct Member {
    pub name: String,
    pub value: Value,
}

/// A JSON value and where it starts in its file.
#[derive(Debug, PartialEq, Eq)]
pub struct Value {
    pub position: Position,
    pub json: Json,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Json {
    Null,
    Bool(bool),
    /// The number as the file writes it, such as `1.0` or `1e3`.
    Number(String),
    String(String),
    Array(Vec<Value>),
    Object(Vec<Member>),
}

/// A place in a file. Both numbers start at 1; a line ends at a line feed, and a column
/// counts characters, not bytes.
/// Positions are ordered as a reader meets them: by line, then by column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

/// One reason the scan is incomplete.
#[derive(Debug, PartialEq, Eq)]
pub struct Incomplete {
    /// The input the reason is about, as it was given.
    pub path: PathBuf,
    /// Where in that input, when the reason has a place.
    pub position: Option<Position>,
    pub reason: Reason,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Reason {
    /// The file could not be read. The text is the kind of failure as Rust names it, such as
    /// `entity not found`, not the operating system's message.
    Unreadable(String),
    /// The file is not JSON, even with comments and trailing commas allowed. The text is
    /// the parser's message.
    NotJson(String),
    /// An object writes this key a second time. `first` is where the first one's value
    /// starts. Both members are in the model.
    DuplicateKey { key: String, first: Position },
    /// The file nests arrays and objects deeper than the collector reads.
    TooDeep,
    /// The file has no `tools` array where a `tools/list` response keeps one.
    NoTools,
    /// A `tools` member is not an array, or a `result` member is not an object, so what it
    /// holds is not in the model.
    WrongType,
    /// An entry of `tools` is not an object, and is not in the model.
    NotATool,
    /// The response carries a `nextCursor`: the list goes on in a page the file does not hold.
    CutShort,
}
