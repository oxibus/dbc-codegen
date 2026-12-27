use dbc_codegen::Config;

/// Generate code for a message with the multiplexor `Mux`.
fn try_generate(signals: &str, sg_mul_val: &str) -> anyhow::Result<String> {
    let dbc = format!(
        r#"
VERSION ""

NS_ :

BS_:

BU_: ECU

BO_ 1 Msg: 8 ECU
 SG_ Mux M : 0|16@1+ (1,0) [0|65535] "" ECU
{signals}

{sg_mul_val}
"#
    );
    Config::builder()
        .dbc_name("multiplexing.dbc")
        .dbc_content(&dbc)
        .build()
        .generate()
}

/// Same as [`try_generate`], but returns the innermost error.
fn generate(signals: &str, sg_mul_val: &str) -> String {
    try_generate(signals, sg_mul_val)
        .expect_err("unsupported multiplexing must fail")
        .root_cause()
        .to_string()
}

#[test]
fn several_multiplexors() {
    let err = generate(r#" SG_ Mux2 M : 16|8@1+ (1,0) [0|0] "" ECU"#, "");
    insta::assert_snapshot!(err, @"extended multiplexing is not supported: signal `Mux2` is an additional multiplexor");

    // The value of the nested multiplexor does not fit into the main one
    let err = generate(
        " SG_ Nested m1M : 16|32@1+ (1,0) [0|0] \"\" ECU\n SG_ Sig m65536 : 48|8@1+ (1,0) [0|0] \"\" ECU",
        "",
    );
    insta::assert_snapshot!(err, @"extended multiplexing is not supported: signal `Nested` is an additional multiplexor");

    let err = generate(
        r#" SG_ Sig m1 : 16|8@1+ (1,0) [0|0] "" ECU"#,
        "SG_MUL_VAL_ 1 Sig Other 1-1;",
    );
    insta::assert_snapshot!(err, @"signal `Sig` is multiplexed by `Other`, which is not the multiplexor of the message");
}

#[test]
fn too_many_values() {
    let err = generate(
        r#" SG_ Sig m0 : 16|8@1+ (1,0) [0|0] "" ECU"#,
        "SG_MUL_VAL_ 1 Sig Mux 0-65535;",
    );
    insta::assert_snapshot!(err, @"signal `Sig` is multiplexed by too many values, only 256 are supported");
}

#[test]
fn impossible_values() {
    let mux = r#" SG_ Sig m0 : 16|8@1+ (1,0) [0|0] "" ECU"#;
    let err = generate(mux, "SG_MUL_VAL_ 1 Sig Mux 65536-65537;");
    insta::assert_snapshot!(err, @"multiplexor `Mux` of message `Msg` cannot have any of the values that `SG_MUL_VAL_` lists for signal `Sig`");

    // Ignored if other values are possible
    let code = try_generate(mux, "SG_MUL_VAL_ 1 Sig Mux 65535-65536;").unwrap();
    assert!(code.contains("pub fn set_m65535(") && !code.contains("pub fn set_m65536("));
}

#[test]
fn reversed_range() {
    let err = generate(
        r#" SG_ Sig m1 : 16|8@1+ (1,0) [0|0] "" ECU"#,
        "SG_MUL_VAL_ 1 Sig Mux 5-3, 1-1;",
    );
    insta::assert_snapshot!(err, @"`SG_MUL_VAL_` lists the reversed range 5-3 for signal `Sig`");
}

/// Files can have outdated entries for signals that no longer exist.
#[test]
fn values_of_missing_signals_are_ignored() {
    let sig = r#" SG_ Sig m1 : 16|8@1+ (1,0) [0|0] "" ECU"#;
    try_generate(sig, "SG_MUL_VAL_ 1 Gone Other 1-2;").unwrap();
}

/// The limit only applies to `SG_MUL_VAL_`, which can list many values in a few characters.
#[test]
fn many_values() {
    let signals: Vec<String> = (0..300)
        .map(|v| format!(" SG_ Sig{v} m{v} : 16|8@1+ (1,0) [0|0] \"\" ECU"))
        .collect();
    let code = try_generate(&signals.join("\n"), "").unwrap();
    assert!(code.contains("pub fn set_m299("));
}

/// The value of the signal itself is not in the list, so the signal is not present for it.
#[test]
fn only_listed_values() {
    let code = try_generate(
        r#" SG_ Sig m0 : 16|8@1+ (1,0) [0|0] "" ECU"#,
        "SG_MUL_VAL_ 1 Sig Mux 1-2;",
    )
    .unwrap();
    assert!(!code.contains("pub fn set_m0("));
    assert!(code.contains("pub fn set_m1(") && code.contains("pub fn set_m2("));
}

#[test]
fn nested_multiplexor_only() {
    let dbc = "VERSION \"\"\n\nNS_ :\n\nBS_:\n\nBU_: ECU\n\nBO_ 1 Msg: 8 ECU\n SG_ Nested m1M : 0|8@1+ (1,0) [0|0] \"\" ECU\n";
    let err = Config::builder()
        .dbc_name("multiplexing.dbc")
        .dbc_content(dbc)
        .build()
        .generate()
        .unwrap_err();
    insta::assert_snapshot!(err.root_cause(), @"extended multiplexing is not supported: signal `Nested` is an additional multiplexor");
}
