use dbc_codegen::{Config, FeatureConfig};

#[test]
fn signal_names_in_errors_are_optional() {
    let dbc = r#"
VERSION ""

NS_ :

BS_:

BU_: ECU

BO_ 1 Msg: 8 ECU
 SG_ Sig : 0|8@1+ (1,0) [0|100] "" ECU
"#;
    for (names, expected) in [
        (FeatureConfig::Always, r#"signal: Some("Sig"),"#),
        (
            FeatureConfig::Gated("names"),
            r#"signal: cfg!(feature = "names").then_some("Sig"),"#,
        ),
        (FeatureConfig::Never, "signal: None,"),
    ] {
        let code = Config::builder()
            .dbc_name("names.dbc")
            .dbc_content(dbc)
            .error_signal_names(names)
            .build()
            .generate()
            .unwrap();
        assert!(code.contains(expected), "{expected} not found in\n{code}");
    }
}
