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
