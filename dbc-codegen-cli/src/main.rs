use std::borrow::Cow;
use std::io;
use std::path::{Path, PathBuf};
use std::process::exit;

use can_dbc::decode_cp1252;
use clap::Parser;
use dbc_codegen::Config;

/// Generate Rust `struct`s from a `dbc` file.
#[derive(Debug, Parser)]
#[command(version)]
struct Cli {
    /// Path to a `.dbc` file
    dbc_path: PathBuf,

    /// Target directory to write Rust source file(s) to
    out_path: PathBuf,

    /// Enable debug printing
    #[arg(long)]
    debug: bool,
}

/// Read a DBC file. Many tools save them as Windows-1252 instead of UTF-8.
fn read_dbc(path: &Path) -> io::Result<String> {
    let bytes = std::fs::read(path)?;
    String::from_utf8(bytes).or_else(|e| {
        decode_cp1252(e.as_bytes())
            .map(Cow::into_owned)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, e))
    })
}

fn main() {
    let args = Cli::parse();
    let dbc_file = read_dbc(&args.dbc_path).unwrap_or_else(|e| {
        eprintln!("could not read `{}`: {e}", args.dbc_path.display());
        exit(exitcode::NOINPUT);
    });
    let dbc_file_name = args
        .dbc_path
        .file_name()
        .unwrap_or_else(|| args.dbc_path.as_ref())
        .to_string_lossy();

    if !args.out_path.is_dir() {
        eprintln!(
            "Output path needs to point to a directory (checked {})",
            args.out_path.display()
        );
        exit(exitcode::CANTCREAT);
    }

    let messages_path = args.out_path.join("messages.rs");

    if let Err(e) = Config::builder()
        .dbc_name(&dbc_file_name)
        .dbc_content(&dbc_file)
        .debug_prints(args.debug)
        .build()
        .write_to_file(messages_path)
    {
        eprintln!("could not convert `{}`: {e:#}", args.dbc_path.display());
        if args.debug {
            eprintln!("details: {e:?}");
        }
        exit(exitcode::NOINPUT)
    }
}
