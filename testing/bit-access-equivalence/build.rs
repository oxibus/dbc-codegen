//! Generate a synthetic DBC file covering signal layouts, generate code for it with dbc-codegen,
//! and generate a table of test cases calling the generated accessors.
//!
//! - 8-byte frames: every (byte order, length, signedness) layout starting in the first byte
//!   (the generated code depends only on `start % 8` and the byte index), plus every layout
//!   ending at the last bit of the frame.
//! - 64-byte CAN FD frames: edge layouts for every length.

use std::env::var;
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

use anyhow::Result;
use dbc_codegen::Config;

/// Maximum number of signals in one generated message.
const SIGNALS_PER_MESSAGE: usize = 64;
/// Frame bits for the 8-byte frame layouts.
const BITS_8: u64 = 64;
/// Start bits below this value are tested with every length in 8-byte frames.
const FULL_STARTS_8: u64 = 8;

#[derive(Clone, Copy)]
struct Layout {
    big_endian: bool,
    signed: bool,
    /// Start of the bit range, `Lsb0` numbering for little endian, `Msb0` for big endian.
    start: u64,
    len: u64,
    /// Frame size in bytes.
    frame: u64,
}

impl Layout {
    /// Start bit as written in the DBC file.
    fn dbc_start(&self) -> u64 {
        if self.big_endian {
            // Motorola signals: the start bit is the MSB in the "sawtooth" numbering.
            (self.start / 8) * 8 + 7 - self.start % 8
        } else {
            self.start
        }
    }

    /// The raw type used by the generated `*_raw_val` accessors.
    fn raw_type(&self) -> String {
        let bits = self.len.next_power_of_two().max(8);
        format!("{}{bits}", if self.signed { 'i' } else { 'u' })
    }
}

fn layouts() -> Vec<Layout> {
    let mut result = Vec::new();
    let push = |result: &mut Vec<Layout>, frame, start, len| {
        for big_endian in [false, true] {
            for signed in [false, true] {
                result.push(Layout {
                    big_endian,
                    signed,
                    start,
                    len,
                    frame,
                });
            }
        }
    };

    // 8-byte frames: all lengths for the first starts, and every layout ending at the last bit
    for start in 0..BITS_8 {
        for len in 1..=BITS_8 - start {
            if start < FULL_STARTS_8 || start + len == BITS_8 {
                push(&mut result, 8, start, len);
            }
        }
    }

    // 64-byte frames: edge layouts for every length
    let bits = 512;
    for len in 1..=64 {
        let mut starts = vec![
            0,
            1,
            7,
            8,
            255,
            256 - len.min(8),
            bits - len,
            bits - len - 1,
        ];
        starts.sort_unstable();
        starts.dedup();
        for start in starts {
            if start + len <= bits {
                push(&mut result, 64, start, len);
            }
        }
    }

    result
}

fn main() -> Result<()> {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../src");
    let out = PathBuf::from(var("OUT_DIR")?);

    // Group layouts into messages of the same frame size.
    let mut messages: Vec<Vec<Layout>> = Vec::new();
    for layout in layouts() {
        match messages.last_mut() {
            Some(list) if list[0].frame == layout.frame && list.len() < SIGNALS_PER_MESSAGE => {
                list.push(layout);
            }
            _ => messages.push(vec![layout]),
        }
    }

    let mut dbc = String::from("VERSION \"\"\n\nNS_ :\n\nBS_:\n\nBU_: ECU\n\n");
    let mut fns = String::new();
    let mut table = String::from("pub static MESSAGES: &[Msg] = &[\n");
    for (msg_idx, list) in messages.iter().enumerate() {
        let msg_id = msg_idx + 1;
        let msg = format!("M{msg_id}");
        let frame = list[0].frame;
        writeln!(dbc, "BO_ {msg_id} {msg}: {frame} ECU")?;
        let mut get = String::new();
        let mut set = String::new();
        writeln!(
            table,
            "    Msg {{ name: \"{msg}\", frame: {frame}, get: get_{msg_idx}, set: set_{msg_idx}, cases: &["
        )?;
        for (sig_idx, layout) in list.iter().enumerate() {
            let sig = format!("S{sig_idx}");
            let field = format!("s{sig_idx}");
            let order = if layout.big_endian { 0 } else { 1 };
            let sign = if layout.signed { '-' } else { '+' };
            writeln!(
                dbc,
                " SG_ {sig} : {}|{}@{order}{sign} (1,0) [0|0] \"\" ECU",
                layout.dbc_start(),
                layout.len,
            )?;
            let Layout {
                big_endian,
                signed,
                start,
                len,
                ..
            } = *layout;
            writeln!(
                table,
                "        Case {{ name: \"{msg}.{sig}\", big_endian: {big_endian}, signed: {signed}, \
                 start: {start}, end: {} }},",
                start + len
            )?;
            writeln!(get, "    out.push(i128::from(m.{field}_raw_val()));")?;
            let typ = layout.raw_type();
            writeln!(
                set,
                "    let mut m = {msg}::try_from(payload).expect(\"payload\");\n    \
                 m.set_{field}_raw_val(value as {typ});\n    out.push(m.raw().to_vec());"
            )?;
        }
        writeln!(table, "    ] }},")?;
        writeln!(
            fns,
            "fn get_{msg_idx}(payload: &[u8], out: &mut Vec<i128>) {{\n    \
             let m = {msg}::try_from(payload).expect(\"payload\");\n{get}}}\n"
        )?;
        writeln!(
            fns,
            "#[allow(\n    clippy::cast_possible_truncation,\n    clippy::cast_possible_wrap,\n    clippy::unnecessary_cast\n)]\n\
             fn set_{msg_idx}(payload: &[u8], value: u64, out: &mut Vec<Vec<u8>>) {{\n{set}}}\n"
        )?;
        writeln!(dbc)?;
    }
    table.push_str("];\n");

    fs::write(out.join("layouts.dbc"), &dbc)?;
    fs::write(out.join("cases.rs"), fns + &table)?;
    Config::builder()
        .dbc_name("layouts.dbc")
        .dbc_content(&dbc)
        .allow_dead_code(true)
        .build()
        .write_to_file(out.join("messages.rs"))?;
    Ok(())
}
