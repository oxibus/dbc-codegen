use dbc_codegen::Config;

/// Generate code for a message with these attributes, and return its cycle time.
fn cycle_time(attributes: &str) -> Option<String> {
    let dbc = format!(
        r#"
VERSION ""

NS_ :

BS_:

BU_: ECU

BO_ 1 Msg: 8 ECU
 SG_ Value : 0|8@1+ (1,0) [0|0] "" ECU

BA_DEF_ BO_ "GenMsgCycleTime" INT 0 65535;
{attributes}
"#
    );
    let code = Config::builder()
        .dbc_name("cycle_time.dbc")
        .dbc_content(&dbc)
        .build()
        .generate()
        .unwrap();
    let (_, value) = code.split_once("pub const MESSAGE_CYCLE_TIME_MS: u32 = ")?;
    Some(value.split_once(';')?.0.to_string())
}

#[test]
fn default_cycle_time_is_used_without_an_assigned_one() {
    let default = |ms| format!(r#"BA_DEF_DEF_ "GenMsgCycleTime" {ms};"#);
    let assigned = |ms| format!(r#"BA_ "GenMsgCycleTime" BO_ 1 {ms};"#);

    assert_eq!(cycle_time(""), None);
    assert_eq!(cycle_time(&default(0)), None);
    assert_eq!(cycle_time(&default(100)).as_deref(), Some("100"));
    for ms in [0, 20] {
        let attributes = format!("{}\n{}", default(100), assigned(ms));
        assert_eq!(cycle_time(&attributes), Some(ms.to_string()));
    }
}
