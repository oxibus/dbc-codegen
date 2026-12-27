use std::fs;
use std::path::Path;
use std::process::{Command, Output};

const DBC: &str = r#"
VERSION ""

NS_ :

BS_:

BU_: ECU

BO_ 1 Msg: 8 ECU
 SG_ Value : 0|8@1+ (1,0) [0|0] "°C" ECU
"#;

/// Generate code for a file with this content in `dir`.
fn run(dir: &Path, dbc: &[u8]) -> Output {
    let dbc_path = dir.join("test.dbc");
    fs::write(&dbc_path, dbc).unwrap();
    Command::new(env!("CARGO_BIN_EXE_dbc-codegen"))
        .args([&dbc_path, dir])
        .output()
        .unwrap()
}

#[test]
fn encodings_and_errors() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("encodings_and_errors");
    fs::create_dir_all(&dir).unwrap();
    let generated = || fs::read_to_string(dir.join("messages.rs")).unwrap();
    let stderr = |output: &Output| String::from_utf8_lossy(&output.stderr).into_owned();

    let output = run(&dir, DBC.as_bytes());
    assert!(output.status.success());
    assert_eq!(stderr(&output), "");
    let expected = generated();
    assert!(expected.contains("°C"));

    // The same file in Windows-1252, where all of its characters are a single byte, also works, with a warning
    fs::remove_file(dir.join("messages.rs")).unwrap();
    let cp1252: Vec<u8> = DBC.chars().map(|c| u8::try_from(c).unwrap()).collect();
    let output = run(&dir, &cp1252);
    assert!(output.status.success());
    assert!(stderr(&output).contains("is not UTF-8, reading it as Windows-1252"));
    assert_eq!(generated(), expected);

    // An error keeps the previous code
    let output = run(&dir, b"invalid");
    assert!(!output.status.success());
    assert!(stderr(&output).contains("could not convert"));
    assert_eq!(generated(), expected);
}
