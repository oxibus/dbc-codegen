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
    insta::assert_snapshot!(code, @r#"
    /// The name of the DBC file this code was generated from
    #[allow(dead_code)]
    pub const DBC_FILE_NAME: &str = "error.dbc";
    /// The version of the DBC file this code was generated from
    #[allow(dead_code)]
    pub const DBC_FILE_VERSION: &str = "";
    #[allow(unused_imports)]
    use embedded_can::{Id, StandardId, ExtendedId};
    #[allow(unused_imports)]
    use crate::powertrain::CanError as CanError;
    /// All messages
    #[derive(Clone, Copy)]
    pub enum Messages {}
    impl Messages {
        /// Read message from CAN frame
        #[inline(never)]
        pub fn from_can_message(id: Id, _payload: &[u8]) -> Result<Self, CanError> {
            Err(CanError::UnknownMessageId(id))
        }
    }
    "#);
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
