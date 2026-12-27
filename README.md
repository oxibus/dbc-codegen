# CAN DBC code generator for Rust

[![GitHub repo](https://img.shields.io/badge/github-oxibus/dbc--codegen-8da0cb?logo=github)](https://github.com/oxibus/dbc-codegen)
[![crates.io version](https://img.shields.io/crates/v/dbc-codegen)](https://crates.io/crates/dbc-codegen)
[![crate usage](https://img.shields.io/crates/d/dbc-codegen)](https://crates.io/crates/dbc-codegen)
[![docs.rs status](https://img.shields.io/docsrs/dbc-codegen)](https://docs.rs/dbc-codegen)
[![crates.io license](https://img.shields.io/crates/l/dbc-codegen)](https://github.com/oxibus/dbc-codegen)
[![CI build status](https://github.com/oxibus/dbc-codegen/actions/workflows/ci.yml/badge.svg)](https://github.com/oxibus/dbc-codegen/actions)
[![Codecov](https://img.shields.io/codecov/c/github/oxibus/dbc-codegen)](https://app.codecov.io/gh/oxibus/dbc-codegen)

Generates Rust messages from a `dbc` file. DBC files are descriptions of CAN frames.
See [this post](https://www.kvaser.com/developer-blog/an-introduction-j1939-and-dbc-files/)
for an introduction.

## Installation

Install published version using [cargo](https://doc.rust-lang.org/cargo/getting-started/installation.html):

```bash
cargo install dbc-codegen-cli
```
Install latest version from the git repository:

```bash
cargo install dbc-codegen-cli --git https://github.com/oxibus/dbc-codegen --branch main
```

## Using dbc-codegen

Generate `messages.rs` from `example.dbc` using the CLI:

```bash
dbc-codegen testing/dbc-examples/example.dbc dir/where/messages_rs/file/is/written
```

The CLI uses the default options. To change them, generate the code in your `build.rs` file instead.
See the [`Config`](https://docs.rs/dbc-codegen/latest/dbc_codegen/struct.Config.html) docs for a complete list of options.
DBC files should be UTF-8. The CLI reads other files as the obsolete Windows-1252 and prints a warning.
In `build.rs`, convert the file to UTF-8, or decode it with `can_dbc::decode_cp1252`.

```rust,no_run
use std::env::var;
use std::path::PathBuf;
use std::fs::read_to_string;

use dbc_codegen::{Config, FeatureConfig};

fn main() {
    let dbc_path = "../dbc-examples/example.dbc";
    let dbc_file = read_to_string(dbc_path).unwrap();
    println!("cargo:rerun-if-changed={dbc_path}");

    let path = PathBuf::from(var("OUT_DIR").unwrap()).join("messages.rs");

    Config::builder()
        .dbc_name("example.dbc")
        .dbc_content(&dbc_file)
        //.impl_arbitrary(FeatureConfig::Gated("arbitrary")) // optional
        //.impl_debug(FeatureConfig::Always)                 // optional
        .build()
        .write_to_file(path)
        .unwrap();
}
```

## Using generated Rust code

dbc-codegen generates a Rust file that is usually placed into the `OUT_DIR` directory.
Here is an example [`testing/can-messages/Cargo.toml`](testing/can-messages/Cargo.toml) which defines dependencies and features that are used in generated message file.

The generated code is `no_std` and alloc-free, and needs Rust 1.87 or later. It depends only on the [`embedded-can`](https://crates.io/crates/embedded-can) crate,
plus any optional crates enabled in the configuration (e.g. `arbitrary`, `defmt`, or `serde` together with `serde_bytes`).
Signals are read and written with plain shift and mask operations on the payload bytes, so the accessors contain no panic paths.

### Project setup

To use the code, add this code to your `lib.rs` (or `main.rs`):

```rust,ignore
// Import the generated code.
mod messages {
    include!(concat!(env!("OUT_DIR"), "/messages.rs"));
}
```

The generated code avoids warnings from the default compiler and Clippy lints, except for those that depend on the DBC file,
e.g. `clippy::too_many_arguments` for a message with many signals,
or `clippy::approx_constant` for a factor or limit that is close to a constant like π. Use `allow_dead_code(true)` in the generator config if you do not use all of the code.
To allow these or any stricter lints that your crate enables, add them to the generated module:

```rust,ignore
#[allow(clippy::approx_constant, clippy::pedantic, clippy::too_many_arguments)]
mod messages {
    include!(concat!(env!("OUT_DIR"), "/messages.rs"));
}
```

Signals with a fractional factor or offset use `f32`, or `f64` if `f32` cannot represent all of their values.
Setters of scaled signals round to the nearest raw value, and halves away from zero.
Signals listed in `SIG_VALTYPE_` contain IEEE 754 floats, and also use `f32` or `f64`. Value descriptions of these signals are ignored.

You will most likely want to interact with the generated `Messages` enum, and call `Messages::from_can_message(id, &payload)`.

Messages with several or nested multiplexors are not supported, and are an error when generating the code.

Note: The generated code contains a lot of documentation.
Give it a try:

```bash
cargo doc --open
```

### Signal values

A signal `Foo` has these getters, and a `set_*` method for each of them:

| Getter | Value |
|---|---|
| `foo()` | The enum if the signal has value descriptions (`VAL_`), otherwise the physical value |
| `foo_phys_val()` | The physical value, i.e. `raw * factor + offset`. Only generated if `foo()` does not return it |
| `foo_raw_val()` | The integer in the payload. Its setter does not check the range, and ignores bits that do not fit |

Inverted bits, i.e. single bits with a physical value of `0` if set and `1` if not, only have `foo()` if they have value
descriptions. Otherwise, it would be easy to miss that `foo()` was the raw bit before version 0.5.

Multiplexors only have `foo_raw_val()` and `foo_multiplexed()`, which returns the signals selected by the multiplexor.
They are set together with these signals using `set_m0()`, `set_m1()`, etc.

### Optional impls

The generator config has the following flags that control what code gets generated:

- `impl_debug`: implements `Debug` for messages. `{:?}` prints the payload bytes, and `{:#?}` the signals.
- `impl_defmt`: implements [`defmt::Format`](https://docs.rs/defmt/1/defmt/trait.Format.html) for all generated types, including `CanError`.
  Also requires you to add `defmt` crate (version 1.x) as a dependency of the crate.
- `impl_arbitrary`: enables implementation of [`Arbitrary`](https://docs.rs/arbitrary/1.0.0/arbitrary/trait.Arbitrary.html) trait.
  Also requires you to add `arbitrary` crate (version 1.x) as a dependency of the crate.
- `impl_serde`: implements `Serialize` and `Deserialize` for messages, using their payload bytes.
  Also requires you to add `serde` (with its `derive` feature) and `serde_bytes` crates as dependencies of the crate.
- `impl_embedded_can_frame`: implements `embedded_can::Frame` for messages. (Enabled by default)
- `impl_error`: Implements `core::error::Error` for `CanError`. This makes it easy to use crates like `anyhow` for error handling.
- `check_ranges`: checks values against the DBC minimum and maximum in signal setters. (Enabled by default)
  A range of `[0|0]` means that the DBC file does not specify the limits.
  Setters always reject values that do not fit into the bits of the signal.
  Getters and `from_can_message` never check the range, because messages often use values outside of it, e.g. for "not available".
- `error_signal_names`: stores the name of the signal in `CanError::ParameterOutOfRange`. (Enabled by default)
  Disable it to make the binary smaller. The `signal` field is then `None`, so the code that handles errors stays the same.

These implementations can be enabled, disabled, or placed behind feature guards, like so:

```rust,no_run
use dbc_codegen::{Config, FeatureConfig};

Config::builder()
    // this will generate Debug implementations
    .impl_debug(FeatureConfig::Always)

    // this will generate Error implementations behind a `#[cfg(feature = "std")]` guard
    .impl_error(FeatureConfig::Gated("std"))

    // this will disable range checks
    .check_ranges(FeatureConfig::Never);
```

To have signal names in debug builds only, without a feature, use the build profile in `build.rs`:

```rust,no_run
use dbc_codegen::{Config, FeatureConfig};

let is_debug = std::env::var("PROFILE").unwrap() == "debug";
Config::builder()
    .error_signal_names(if is_debug { FeatureConfig::Always } else { FeatureConfig::Never });
```

New messages have all unused bits set to 0. Use `padding_bit_value(true)` to set them to 1.

### Several DBC files

Every generated file has its own `CanError` type. Use `error_type_path` to share the one from another file, so that all errors have the same type:

```rust,no_run
use std::fs::read_to_string;
use dbc_codegen::Config;

let powertrain = read_to_string("powertrain.dbc").unwrap();
let body = read_to_string("body.dbc").unwrap();

// Defines `CanError`. Include this file as `mod powertrain`.
Config::builder().dbc_name("powertrain.dbc").dbc_content(&powertrain)
    .build().write_to_file("powertrain.rs").unwrap();

// Uses `CanError` from `powertrain.rs` instead of defining its own.
Config::builder().dbc_name("body.dbc").dbc_content(&body)
    .error_type_path("crate::powertrain::CanError")
    .build().write_to_file("body.rs").unwrap();
```

### Attribute-driven constants

Many DBCs contain additional metadata in `BA_` attributes - for example, parameters describing an AUTOSAR E2E protection scheme for specific CAN signals. `attribute_structs` lets you expose this metadata as typed constants in the generated message types.

You can declare a struct in your own crate and map each field to a DBC attribute, derived signal, or a literal:

```rust,no_run
use dbc_codegen::{AttributeField, AttributeScope, AttributeStruct, Config, FieldSource};

// `data_protection::E2EDataIdInfo { data_id, start_byte, width_bit }` is a type defined in your crate.
let e2e = AttributeStruct {
    type_path: "data_protection::E2EDataIdInfo",
    const_name: "E2E",
    scope: AttributeScope::Signal,   // One const per matching signal
    require: "E2EDataId",            // Only signals carrying this attribute
    fields: &[
        AttributeField { name: "data_id",    source: FieldSource::Attr("E2EDataId") },
        AttributeField { name: "start_byte",  source: FieldSource::StartByte },
        AttributeField { name: "width_bit",   source: FieldSource::Attr("E2EDataLength") },
    ],
    for_node: None,
};

let dbc_file = "";
Config::builder()
    .dbc_name("example.dbc")
    .dbc_content(dbc_file)
    .attribute_structs(&[e2e])
    .build()
    .generate()
    .unwrap();
```

For every signal that carries an `E2EDataId` attribute, this generates:

```rust,ignore
impl SomeMessage {
    pub const SOME_SIGNAL_E2E: data_protection::E2EDataIdInfo =
        data_protection::E2EDataIdInfo { data_id: 373, start_byte: 0, width_bit: 48 };
}
```

DBCs can also attach attributes to relations between a node and a signal (`BA_DEF_REL_ BU_SG_REL_` / `BA_REL_`) or a node and a message (`BA_DEF_REL_ BU_BO_REL_` / `BA_REL_`), for example, a signal timeout. `AttributeScope::NodeSignal` emits one const per receiving node of a matching signal, and `AttributeScope::NodeMessage` emits one const per node related to a matching message. `FieldSource::NodeName` exposes the related node's name and is only valid with these two scopes:

```rust,no_run
use dbc_codegen::{AttributeField, AttributeScope, AttributeStruct, Config, FieldSource};

// `relation::SigTimeoutInfo { node, timeout_ms }` is a type defined in your crate.
let sig_timeout = AttributeStruct {
    type_path: "relation::SigTimeoutInfo",
    const_name: "SIG_TIMEOUT",
    scope: AttributeScope::NodeSignal,     // One const per receiving node of a matching signal
    require: "GenSigTimeoutTime",          // Only nodes carrying this relation attribute
    fields: &[
        AttributeField { name: "node",       source: FieldSource::NodeName },
        AttributeField { name: "timeout_ms", source: FieldSource::Attr("GenSigTimeoutTime") },
    ],
    for_node: None,
};

let dbc_file = "";
Config::builder()
    .dbc_name("example.dbc")
    .dbc_content(dbc_file)
    .attribute_structs(&[sig_timeout])
    .build()
    .generate()
    .unwrap();
```

For every signal and receiving node pair that carries a `GenSigTimeoutTime` relation attribute, this generates:

```rust,ignore
impl SomeMessage {
    pub const SOME_SIGNAL_ECU2_SIG_TIMEOUT: relation::SigTimeoutInfo =
        relation::SigTimeoutInfo { node: "ECU2", timeout_ms: 60 };
}
```

If you're generating code for a single node/ECU, you can set `for_node` to the node name to generates constants only for relation attributes that are relevant to the specific node. This also removes the node name from the constant names, making the generated code node/ECU name-agnostic.

```rust,no_run
use dbc_codegen::{AttributeField, AttributeScope, AttributeStruct, Config, FieldSource};

let sig_timeout_for_ecu2 = AttributeStruct {
    type_path: "relation::SigTimeoutInfo",
    const_name: "SIG_TIMEOUT",
    scope: AttributeScope::NodeSignal,
    require: "GenSigTimeoutTime",
    fields: &[
        AttributeField { name: "node",       source: FieldSource::NodeName },
        AttributeField { name: "timeout_ms", source: FieldSource::Attr("GenSigTimeoutTime") },
    ],
    for_node: Some("ECU2"),
};

let dbc_file = "";
Config::builder()
    .dbc_name("example.dbc")
    .dbc_content(dbc_file)
    .attribute_structs(&[sig_timeout_for_ecu2])
    .build()
    .generate()
    .unwrap();
```

```rust,ignore
impl SomeMessage {
    pub const SOME_SIGNAL_SIG_TIMEOUT: relation::SigTimeoutInfo =
        relation::SigTimeoutInfo { node: "ECU2", timeout_ms: 60 };
}
```

### Field/variant rename rules

If some field name starts with a non-alphabetic character or is a Rust keyword then it is prefixed with `x`.

For example:

```dbc
SG_ Five : 28|2@0+ (1,0) [0|3] "" Dolor
VAL_ 512 Five 0 "0Off" 1 "1On" 2 "2Oner" 3 "3Onest";
```

…is generated as:

```rust
pub enum BarFive {
    X0off,
    X1on,
    X2oner,
    X3onest,
    Other(u8),
}
```

`Type` here:

```dbc
SG_ Type : 30|1@0+ (1,0) [0|1] "boolean" Dolor
```

…conflicts with the Rust keyword `type`. Therefore, we prefix it with `x`:

```rust,ignore
pub fn xtype(&self) -> BarType
```

If several names are the same in Rust, all but the first get a number. For example, the signals `Foo_Bar` and `FOO_BAR` have the getters `foo_bar()` and `foo_bar_2()`.
The documentation of the generated code has the original name.

### Value descriptions

Signals with value descriptions (`VAL_`) use a generated enum in `new()`, getters and setters:

* The described values are raw, so the scaling and the DBC range do not apply to them. Values that do not fit into the signal are ignored.
* A negative value of an unsigned signal, or a too large one of a signed signal, stands for the value with the same bits. For example, `-1` means that all bits are set.
* If a value has several descriptions, the first one is used.
* `Other` holds the physical value of anything without a description. If a value is described as `Other`, its variant is named `XOther`.
* The sign of a number is a part of the name: `+5V` is `Plus5v`, and `-5V` is `Minus5v`.
* If several values have the same description, its variant holds the raw value, e.g. `Reserved(u8)`. Setting it to a value without this description is an error.
* Convert the enum to a number or `bool` with `From`. If the raw and physical values differ, use `phys_val()` instead, which returns the physical one.

## Upgrading from 0.4

Changes marked with ⚠️ are **not** reported by the compiler. If you upgrade from 0.3, also see [below](#upgrading-from-03).

**Setup:** the generated code no longer needs the `bitvec` crate, and has no `#[allow(...)]` lists. If needed, [allow stricter lints](#project-setup) for your module.

**Inverted bits**, i.e. single bits with a physical value of `0` if set and `1` if not, now use the physical value instead of the raw bit:

- Without value descriptions, `foo()` and `set_foo()` are now `foo_phys_val()` and `set_foo_phys_val()`. Remove your own inversion, or use `foo_raw_val()` to keep the raw bit.
- ⚠️ `new()` stores the opposite bit for the same argument. Check all parameters named `*_phys_val`.
- `bool::from(<enum>)` is now `<enum>.phys_val()`, and returns the opposite.
- ⚠️ The value in `<enum>::Other(bool)` and the `Debug` output are also the opposite.

**Other single bits:**

- ⚠️ Signed ones return `true` if the bit is set, instead of always `false`.
- If the physical values are not 0 and 1, e.g. with a factor of 100, the type is a number instead of `bool`.

**Enums** of signals with value descriptions:

- `_Other` is now `Other`. If a value is described as `Other`, first rename that variant to `XOther`.
- ⚠️ If the signal has a factor or offset, `set_foo(<enum>)` and `new()` now store the described raw value. Remove any workaround for this.
- If the signal has a factor or offset, `phys_val()` replaces `From`, and returns the physical value for all variants. Replace code like `set_foo_raw_val(u8::from(Foo::On))` with `set_foo(Foo::On)`.
- ⚠️ Described values are accepted even if they are outside of the DBC range.
- ⚠️ Variants for several values, e.g. `Reserved(u8)`, hold the raw value. Setting one to a value without this description is an error.
- The sign of a number is a part of the variant name: `-40 C` is now `Minus40C` instead of `X40C`, and `+5V` and `-5V` are `Plus5v` and `Minus5v` instead of sharing `X5v`.
- Other different descriptions with the same Rust name have their own variants, and all but the first get a number. They still share one if they only differ in case, spaces or underscores, e.g. `Not used` and `NOT_USED`.
- Descriptions of values that do not fit into the signal have no variant.

**Numbers:**

- ⚠️ Setters round to the nearest raw value instead of dropping the rest.
- ⚠️ Setters return an error if the value does not fit into the signal, instead of storing a wrong one.
- ⚠️ Limits of `[0|0]` mean that there are none. Their `*_MIN` and `*_MAX` constants are no longer 0.
- Signals with a fractional factor or offset use `f64` if `f32` is not precise enough, e.g. if they have more than 21 bits.
- ⚠️ Signals listed in `SIG_VALTYPE_` are read and written as IEEE 754 floats instead of integers, and have no enum. The compiler does not report this if they already used the same type.

**Multiplexed signals:**

- ⚠️ `set_m0()`, `set_m1()`, etc. replace the multiplexed signals instead of combining them with the current ones. Set all signals in one value, or change the one returned by `foo_multiplexed()`.
- ⚠️ With `padding_bit_value(true)`, new multiplexed values start with all bits set, same as messages.
- ⚠️ If the multiplexor has a factor or offset, these setters now store the index as the raw value.
- ⚠️ With `impl_serde`, multiplexed types use `serde_bytes`, which can change binary formats. JSON stays the same.
- The enum has more variants if `SG_MUL_VAL_` lists a signal for several values.
- `foo_multiplexed()` takes `&self` instead of `&mut self`, so the compiler can report an unused `mut`.

**Errors:**

- `CanError::ParameterOutOfRange` has a `signal` field with the name of the signal. Set `error_signal_names` to leave the names out.
- The `multiplexor` of `CanError::InvalidMultiplexor` is an `i64`.
- With `impl_defmt`, `CanError` implements `defmt::Format`. Remove your own implementation.

**Messages:**

- Names that did not compile before, e.g. because they are the same in Rust, now have a number or an `x`. This also applies to a signal named `Gen`, which is now `xgen()`.
- ⚠️ `MESSAGE_CYCLE_TIME_MS` is also generated for messages that use the default cycle time of the DBC file, unless it is 0.
- ⚠️ `embedded_can::Frame::new_remote()` returns `None` instead of a panic.
- ⚠️ IDs over 11 bits without the extended flag are now `Id::Extended`.

**These DBC files are now an error** when generating the code:

- Several messages with the same ID, or IDs over 29 bits without the extended flag
- Several or nested multiplexors, or multiplexed signals without one
- Multiplexed signals with an index that the multiplexor cannot have
- Signals with reversed ranges, over 256 values, or no possible value in `SG_MUL_VAL_`
- Signals of 0 or more than 64 bits, or with a factor or offset that is infinite or too large
- Float signals with a wrong size, or used as a multiplexor

### Upgrading from 0.3

- ⚠️ Do not simply rename `foo_raw()` to `foo_raw_val()`. The old value was scaled, and the new one is not. Use `foo()`, or `foo_phys_val()` if the signal has value descriptions. For inverted bits, `foo_raw()` was the raw bit, so use `foo_raw_val() != 0`.
- Multiplexors only have `foo_raw_val()`. Apply the factor and offset yourself if there are any.
- `foo()` of a multiplexor is now `foo_multiplexed()`.
- `new()` and `set_foo()` use the enum if the signal has value descriptions. Use `set_foo_phys_val()` to set a number.
- ⚠️ Setters always check the DBC range, not only with the `range_checked` feature. Use `check_ranges(FeatureConfig::Gated("range_checked"))` to keep the feature.

## Development
* This project is easier to develop with [just](https://just.systems/man/en/), a modern alternative to `make`.
* To get a list of available commands, run `just`.
* To run tests, use `just test`.
* This project uses [insta](https://insta.rs) for snapshot testing. To update the snapshots run `just bless`

### lorri for Nix

If using Nix, dbc-codegen is integrated with [lorri](https://github.com/nix-community/lorri) for easy project dependency management. To enable, create a symlink in the top-level working directory:

```sh
ln -s envrc.lorri .envrc
```

## License

Licensed under either of

* Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
* MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)
  at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the
Apache-2.0 license, shall be dual-licensed as above, without any
additional terms or conditions.
