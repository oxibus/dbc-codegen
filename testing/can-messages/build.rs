use std::env::var;
use std::fs::read_to_string;
use std::path::PathBuf;

use anyhow::Result;
use dbc_codegen::{Config, FeatureConfig};

fn main() -> Result<()> {
    println!("cargo:rerun-if-changed=../../src");
    println!("cargo:rerun-if-changed=../can-embedded/src");

    generate("example", "messages.rs", true, false, None)?;
    // Edge cases, which only have to compile without warnings, including unused code
    generate("no-messages", "no_messages.rs", false, false, None)?;
    generate(
        "no-signals",
        "no_signals.rs",
        false,
        false,
        Some("crate::messages::CanError"),
    )?;
    generate("padding", "padding.rs", true, true, None)
}

fn generate(
    dbc_name: &str,
    out_name: &str,
    allow_dead_code: bool,
    padding_bit_value: bool,
    error_type_path: Option<&str>,
) -> Result<()> {
    let dbc_path = format!("../dbc-examples/{dbc_name}.dbc");
    let dbc_file = read_to_string(&dbc_path)?;
    println!("cargo:rerun-if-changed={dbc_path}");

    let path = PathBuf::from(var("OUT_DIR")?).join(out_name);

    let dbc_name = format!("{dbc_name}.dbc");
    let mut config = Config::builder()
        .dbc_name(&dbc_name)
        .dbc_content(&dbc_file)
        .debug_prints(true)
        .allow_dead_code(allow_dead_code)
        .padding_bit_value(padding_bit_value)
        .impl_debug(FeatureConfig::Always)
        .impl_defmt(FeatureConfig::Always)
        .impl_serde(FeatureConfig::Gated("serde"))
        .impl_error(FeatureConfig::Gated("std"))
        .impl_arbitrary(FeatureConfig::Gated("arb"))
        .check_ranges(FeatureConfig::Always)
        .build();
    config.error_type_path = error_type_path;
    config.write_to_file(path)
}
