use dbc_codegen::{Config, FeatureConfig};

/// The check that a value fits into the 12 bits of the signal can only be skipped
/// if the check of the DBC range is always there.
#[test]
fn bits_are_checked_without_the_dbc_range() {
    let dbc = r#"
VERSION ""

NS_ :

BS_:

BU_: ECU

BO_ 1 Msg: 8 ECU
 SG_ Sig : 0|12@1+ (1,0) [0|100] "" ECU
"#;
    for (check_ranges, expected) in [
        (FeatureConfig::Always, false),
        (FeatureConfig::Gated("checks"), true),
        (FeatureConfig::Never, true),
    ] {
        let code = Config::builder()
            .dbc_name("ranges.dbc")
            .dbc_content(dbc)
            .check_ranges(check_ranges)
            .build()
            .generate()
            .unwrap();
        assert_eq!(code.contains("(0..=4095).contains(&value)"), expected);
    }
}
