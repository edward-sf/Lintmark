use std::process::Command;

fn lintmark(arg: &str) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_lintmark"))
        .arg(arg)
        .output()
        .expect("the lintmark binary runs");
    assert!(output.status.success(), "`lintmark {arg}` failed");
    String::from_utf8(output.stdout).expect("the output is UTF-8")
}

#[test]
fn version_prints_the_package_version() {
    assert_eq!(
        lintmark("--version").trim_end(),
        concat!("lintmark ", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn help_lists_the_usage() {
    assert!(lintmark("--help").contains("Usage: lintmark"));
}

#[test]
fn help_lists_the_flag_that_adds_the_audit_set() {
    assert!(lintmark("--help").contains("--audit"));
}

/// Runs `lintmark` with `args`, and gives whether it exited as a success and what it printed.
fn scan(args: &[&str]) -> (bool, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_lintmark"))
        .args(args)
        .output()
        .expect("the lintmark binary runs");
    // No input makes Lintmark panic: a failure is an error message or an incomplete scan.
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(!errors.contains("panicked"), "{errors}");
    let report = String::from_utf8(output.stdout).expect("the output is UTF-8");
    (output.status.success(), report)
}

const INCOMPLETE: &str =
    "Scan incomplete: not everything was checked, so this is not a clean result.\n";

#[test]
fn help_lists_the_flag_that_takes_a_saved_tools_list() {
    assert!(lintmark("--help").contains("--tools-list <SERVER> <FILE>"));
}

#[test]
fn a_run_with_no_input_is_an_error_and_prints_no_report() {
    assert_eq!(scan(&[]), (false, String::new()));
}

#[test]
fn a_second_tools_list_is_an_error_and_prints_no_report() {
    let file = "tests/fixtures/clean/notes/tools.json";

    let run = scan(&["--tools-list", "a", file, "--tools-list", "b", file]);

    assert_eq!(run, (false, String::new()));
}

#[test]
fn a_scan_prints_the_report_of_the_named_server() {
    let file = "tests/fixtures/clean/notes/tools.json";

    let (_, report) = scan(&["--tools-list", "notes", file]);

    assert!(
        report.contains("Server \"notes\"\n  Findings: "),
        "{report}"
    );
}

#[test]
fn a_file_that_cannot_be_read_is_an_incomplete_scan_and_not_a_success() {
    let file = "tests/fixtures/no-such-file.json";

    let (success, report) = scan(&["--tools-list", "notes", file]);

    assert!(!success);
    let reason = "  \"tests/fixtures/no-such-file.json\": cannot be read: \"entity not found\"\n";
    assert!(
        report.starts_with(&format!("{INCOMPLETE}{reason}")),
        "{report}"
    );
}

#[test]
fn a_file_that_is_not_json_is_an_incomplete_scan_and_not_a_success() {
    let file = "tests/fixtures/README.md";

    let (success, report) = scan(&["--tools-list", "notes", file]);

    assert!(!success);
    let reason = "  \"tests/fixtures/README.md\", line 1, column 1: is not JSON: ";
    assert!(
        report.starts_with(&format!("{INCOMPLETE}{reason}")),
        "{report}"
    );
}

#[test]
fn a_file_given_by_its_absolute_path_is_reported_from_the_working_directory() {
    let directory = std::env::current_dir().expect("the working directory is known");
    let file = directory.join("tests/fixtures/no-such-file.json");
    let file = file.to_str().expect("the path is UTF-8");

    let (_, report) = scan(&["--tools-list", "notes", file]);

    assert!(
        report.contains("\n  \"tests/fixtures/no-such-file.json\": cannot be read"),
        "{report}"
    );
}

#[test]
fn a_hostile_server_name_takes_no_effect_in_the_report() {
    let name = "notes\n::error::Forged\x1b[2J ##[error]Forged";
    let file = "tests/fixtures/reporting/terminal-escapes/tools.json";

    let (_, report) = scan(&["--tools-list", name, file]);

    assert!(
        report.contains(r##"Server "notes\n::error::Forged\u{1b}[2J #\u{23}[error]Forged""##),
        "{report}"
    );
    assert!(!report.contains('\x1b'), "{report}");
    for line in report.lines() {
        assert!(!line.trim_start().starts_with("::"), "{line}");
        assert!(!line.contains("##["), "{line}");
    }
}
