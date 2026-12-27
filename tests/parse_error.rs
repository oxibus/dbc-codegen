use dbc_codegen::Config;

#[test]
fn parse_error_has_position() {
    let dbc = r#"
VERSION ""

BU_: ECU

BO_ 1 Msg: 8 ECU
 SG_ Speed 0|8@1+ (1,0) [0|255] "" ECU
"#;
    let err = Config::builder()
        .dbc_name("parse_error.dbc")
        .dbc_content(dbc)
        .build()
        .generate()
        .expect_err("invalid DBC file must fail");

    insta::assert_snapshot!(format!("{err:#}"), @r#"
    could not generate Rust code: could not parse DBC file:  --> 7:12
      |
    7 |  SG_ Speed 0|8@1+ (1,0) [0|255] "" ECU
      |            ^---
      |
      = expected multiplexer_indicator
    "#);
}
