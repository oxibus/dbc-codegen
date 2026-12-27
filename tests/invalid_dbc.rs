use dbc_codegen::Config;

fn try_generate(messages: &str) -> anyhow::Result<String> {
    Config::builder()
        .dbc_name("invalid.dbc")
        .dbc_content(&format!("VERSION \"\"\n\nBU_: ECU\n\n{messages}\n"))
        .build()
        .generate()
}

/// Returns the innermost error.
fn generate(messages: &str) -> String {
    try_generate(messages)
        .expect_err("invalid DBC file must fail")
        .root_cause()
        .to_string()
}

#[test]
fn repeated_message_id() {
    let err = generate("BO_ 256 First: 8 ECU\n\nBO_ 256 Second: 8 ECU");
    insta::assert_snapshot!(err, @"messages `First` and `Second` have the same ID 0x100");
    // The same number is a different ID if it is extended
    try_generate("BO_ 256 Standard: 8 ECU\n\nBO_ 2147483904 Extended: 8 ECU").unwrap();
}

#[test]
fn multiplexed_signal_without_multiplexor() {
    let err = generate("BO_ 1 Msg: 8 ECU\n SG_ Sig m0 : 0|8@1+ (1,0) [0|0] \"\" ECU");
    insta::assert_snapshot!(err, @"signal `Sig` is multiplexed, but the message has no multiplexor");
}

#[test]
fn infinite_scaling() {
    for scaling in ["(1E+999,0)", "(1,-1E+999)"] {
        let err = generate(&format!(
            "BO_ 1 Msg: 8 ECU\n SG_ Sig : 0|8@1+ {scaling} [0|0] \"\" ECU"
        ));
        assert_eq!(
            err,
            "factor or offset of signal `Sig` of message `Msg` is too large"
        );
    }
}

/// The pseudo message can have signals that are not supported, or with the same names as real ones.
#[test]
fn independent_signals_are_ignored() {
    let code = try_generate(
        r#"BO_ 1073741824 VECTOR__INDEPENDENT_SIG_MSG: 0 Vector__XXX
 SG_ Sig : 0|0@1+ (1,0) [0|0] "" Vector__XXX

BO_ 0 Msg: 8 ECU
 SG_ Sig : 0|8@1+ (1,0) [0|0] "" ECU

VAL_ 1073741824 Sig 1 "Unused" ;
VAL_ 0 Sig 1 "On" ;
VAL_ 0 Sig 1 "Repeated" ;"#,
    )
    .unwrap();
    assert_eq!(code.matches("pub enum MsgSig ").count(), 1);
    assert!(code.contains("On,"));
    assert!(!code.contains("Unused") && !code.contains("Repeated"));
}

/// Rust does not allow a single `\r` in documentation.
#[test]
fn comment_with_carriage_return() {
    let code = try_generate("BO_ 1 Msg: 8 ECU\n\nCM_ BO_ 1 \"one\rtwo\r\nthree\";").unwrap();
    assert!(code.contains("/// one\n/// two\n/// three\n"));
}
