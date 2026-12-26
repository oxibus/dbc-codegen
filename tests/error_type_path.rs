use dbc_codegen::Config;

fn generate(path: &str) -> anyhow::Result<String> {
    Config::builder()
        .dbc_name("error.dbc")
        .dbc_content("VERSION \"\"\n\nNS_ :\n\nBS_:\n\nBU_: ECU\n")
        .error_type_path(path)
        .build()
        .generate()
}

#[test]
fn error_type_is_imported() {
    let code = generate("crate::powertrain::CanError").unwrap();
    assert!(code.contains("use crate::powertrain::CanError as CanError;"));
    assert!(!code.contains("enum CanError"));
}

#[test]
fn invalid_path() {
    for path in ["crate::1bad", "crate::Error<u8>"] {
        let err = generate(path).unwrap_err();
        assert_eq!(
            err.root_cause().to_string(),
            format!("error_type_path: {path:?} is not a valid Rust type path")
        );
    }
}
