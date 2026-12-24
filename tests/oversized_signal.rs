use dbc_codegen::Config;

#[test]
fn oversized_float_signal_is_an_error() {
    let dbc = "VERSION \"\"\n\nNS_ :\n\nBS_:\n\nBU_: ECU\n\nBO_ 1 Msg: 16 ECU\n \
               SG_ Big : 0|100@1+ (0.5,0) [0|1000] \"\" ECU\n";
    let err = Config::builder()
        .dbc_name("big.dbc")
        .dbc_content(dbc)
        .build()
        .generate()
        .unwrap_err();
    let err = format!("{err:#}");
    assert!(err.contains("write signal impl `Big`"), "{err}");
    assert!(err.contains("only signals of 1 to 64 bits"), "{err}");
}
