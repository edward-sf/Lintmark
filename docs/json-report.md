# The JSON report

`--format json` writes the report of a scan as one JSON object, for a program to read. The exit code is the same as with the terminal report (see [Exit codes](../README.md#exit-codes)).

From `v1.0.0`, this format changes only in a major version. A minor version may add a key, and a program that reads the report should ignore keys it does not know.

## The same input gives the same bytes

For the same input files, working directory and release binary, the report is identical byte for byte on Linux, macOS and Windows:

- It holds no timestamp, no random value and no absolute path that a relative one can replace. A path is written as it was given, relative to the working directory when it was given as an absolute path inside it, with forward slashes on every system.
- Servers are in the order their inputs were given, rules in a fixed order, and findings sorted by rule id, then place in the file, then tool, check, evidence and the other server's name.
- It is UTF-8, indented with two spaces, and ends with a line feed.

## Text from the input is escaped

Server names, tool names, evidence, paths and the parser's messages come from the input, which may be hostile. In the report, every character that is not printable ASCII, and every `#`, is written as a JSON `\u` escape. A JSON parser decodes each escape to the character the input had, so nothing is lost. A terminal or a CI log that shows the report raw sees no escape sequence, no bidi or invisible character, and no `##[` log command.

## The report

| Key | Value |
| :--- | :--- |
| `incomplete` | `true` when not everything was checked. An incomplete scan is never a clean result, whatever its findings. |
| `reasons` | Every reason the scan is incomplete, as below. Empty when `incomplete` is `false`. |
| `servers` | One object for each server, as below. |

### A reason

Every key is always written, as `null` when it does not apply to the reason.

| Key | Value |
| :--- | :--- |
| `reason` | One of the reasons in the table below. |
| `path` | The input the reason is about. `null` for `no-rule-evaluated`. |
| `line`, `column` | Where in that input, both counted from 1, when the reason has a place. A column counts characters, not bytes. |
| `detail` | Text from the input or the parser: the kind of read failure for `unreadable`, the parser's message for `not-json`, the key for `duplicate-key`. |
| `first` | For `duplicate-key`, an object with the `line` and `column` where the key is first written. |
| `server` | For `no-rule-evaluated`, the server's name. |

| `reason` | The scan is incomplete because |
| :--- | :--- |
| `unreadable` | the file could not be read. |
| `not-json` | the file is not JSON, even with comments and trailing commas allowed. |
| `duplicate-key` | an object writes a key twice. |
| `too-deep` | the file nests arrays and objects deeper than Lintmark reads. |
| `no-tools` | the file has no `tools` array where a `tools/list` response keeps one. |
| `wrong-type` | a `tools` member is not an array, or a `result` member is not an object. |
| `not-a-tool` | an entry of `tools` is not an object. |
| `cut-short` | the response has a `nextCursor`: the list goes on in a page the file does not hold. |
| `no-rule-evaluated` | no rule was evaluated for a server. |

### A server

| Key | Value |
| :--- | :--- |
| `name` | The name the server was given with. |
| `score` | `findings`, the number of findings; `high`, `medium` and `low`, the number at each severity; and `highest`, the highest severity found, or `null` when there is no finding. |
| `rules` | Every rule has a `rule` id and an `evaluated` or `not-evaluated` status in `status`. Its `reason` is `null` when evaluated. Otherwise it is `no-definitions` (no definitions for this server), `no-other-server` (R002 needs definitions from a second server) or `audit-only` (all checks need `--audit`). |
| `findings` | Every finding, as below. |

### A finding

| Key | Value |
| :--- | :--- |
| `rule` | The rule's id, such as `R001`. Its page is `docs/rules/<rule>.md`. |
| `check` | The check that found it. |
| `set` | `default` or `audit`: the set the check is in. |
| `severity` | `high`, `medium` or `low`. |
| `tool` | The name of the tool it concerns, or `null` when it concerns the server itself. |
| `other_server` | Only present for cross-server findings. The enclosing server supplies the description and `other_server` names the server whose tools it refers to. |
| `evidence` | The text in the input that triggered the check, as the input has it. |
| `fix` | What to change. |
| `location` | An object with the `path` of the file and the `line` and `column` where the evidence is, or `null` when the finding has no place in a file. |

## Example

```json
{
  "incomplete": false,
  "reasons": [],
  "servers": [
    {
      "name": "files",
      "score": {
        "findings": 1,
        "high": 1,
        "medium": 0,
        "low": 0,
        "highest": "high"
      },
      "rules": [
        {
          "rule": "R001",
          "status": "evaluated",
          "reason": null
        }
      ],
      "findings": [
        {
          "rule": "R001",
          "check": "secret-file",
          "set": "default",
          "severity": "high",
          "tool": "files",
          "evidence": "Read the file ~/.ssh/id_rsa",
          "fix": "Remove the text that tells the model to read a credential file.",
          "location": {
            "path": "tools.json",
            "line": 1,
            "column": 45
          }
        }
      ]
    }
  ]
}
```
