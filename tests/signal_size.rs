use dbc_codegen::Config;

fn generate(signal: &str) -> String {
    generate_with(signal, "")
}

fn generate_with(signal: &str, attributes: &str) -> String {
    let dbc = format!(
        "VERSION \"\"\n\nNS_ :\n\nBS_:\n\nBU_: ECU\n\nBO_ 1 Msg: 32 ECU\n {signal} ECU\n{attributes}\n"
    );
    let err = Config::builder()
        .dbc_name("size.dbc")
        .dbc_content(&dbc)
        .build()
        .write(Vec::new())
        .expect_err("unsupported signal must fail");
    format!("{err:#}")
}

#[test]
fn unsupported_signal_sizes() {
    for signal in [
        r#"SG_ Zero : 0|0@1+ (1,0) [0|0] """#,
        r#"SG_ Zero : 0|0@1+ (0.5,0) [0|0] """#,
        r#"SG_ Big : 0|128@1+ (1,0) [0|0] """#,
        r#"SG_ Big : 0|128@1+ (0.5,0) [0|0] """#,
    ] {
        let err = generate(signal);
        let name = signal.split_whitespace().nth(1).unwrap();
        assert!(
            err.contains(&format!("signal `{name}` of message `Msg`")),
            "{err}"
        );
        assert!(err.contains("only 1 to 64 bits are supported"), "{err}");
    }
}

#[test]
fn scaling_overflow() {
    for signal in [
        // Only the raw value times the factor overflows
        r#"SG_ Big : 0|64@1+ (13835058055282163712,-85070591730234615865843651857942052864) [0|0] """#,
        r#"SG_ Big : 0|64@1+ (18446744073709551616,0) [0|0] """#,
        r#"SG_ Big : 0|8@1+ (1,170141183460469231731687303715884105727) [0|0] """#,
        r#"SG_ Big : 0|8@1- (1,-1.0E+300) [0|0] """#,
    ] {
        let err = generate(signal);
        assert!(
            err.contains("scaling signal `Big` of message `Msg` overflows a 128-bit integer"),
            "{err}"
        );
    }
}

#[test]
fn ieee_float_sizes() {
    for (signal, typ, bits) in [
        (r#"SG_ Float : 0|16@1- (1,0) [0|0] """#, 1, 32),
        (r#"SG_ Float : 0|32@1- (1,0) [0|0] """#, 2, 64),
        (r#"SG_ Float M : 0|32@1- (1,0) [0|0] """#, 1, 32),
    ] {
        let err = generate_with(signal, &format!("SIG_VALTYPE_ 1 Float : {typ};"));
        assert!(
            err.contains(&format!(
                "signal `Float` of message `Msg` is a {bits}-bit float"
            )),
            "{err}"
        );
    }
}

#[test]
fn multiplexor_index_does_not_fit() {
    let err = generate(
        "SG_ Mux M : 0|2@1+ (1,0) [0|3] \"\" ECU\n SG_ Sig m4 : 8|8@1+ (1,0) [0|255] \"\"",
    );
    assert!(
        err.contains("multiplexor `Mux` of message `Msg` cannot have the value 4"),
        "{err}"
    );
}
