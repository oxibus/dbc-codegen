# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.5.0](https://github.com/oxibus/dbc-codegen/compare/v0.4.0...v0.5.0) - 2026-12-28

The generated code no longer needs `bitvec`. It decodes messages with about 70% fewer instructions, encodes them with over 80% fewer, and needs less than half of the flash with `opt-level = "s"`. This release also fixes many cases of wrong values and of generated code that did not compile.

### Upgrading from 0.4

Most code only needs steps 1 and 2. To upgrade from 0.3, also follow the [notes for 0.3](https://github.com/oxibus/dbc-codegen/blob/v0.5.0/README.md#upgrading-from-03).

**1. Update the dependency** to `dbc-codegen = "0.5"`, generate the code again, and remove `bitvec` from your `Cargo.toml` if you do not use it yourself.

**2. Fix the compile errors:**

| In your code | Change |
|---|---|
| `Foo::_Other(v)` | Use `Foo::Other(v)`. If the DBC file describes a value as `Other`, first rename that variant to `XOther`. |
| `CanError::ParameterOutOfRange { message_id }` | Add `..`, or use the new `signal` field, which is the name of the signal. [`error_signal_names`](https://github.com/oxibus/dbc-codegen/blob/v0.5.0/README.md#optional-impls) can turn the names off to save flash. |
| `CanError::InvalidMultiplexor { multiplexor, .. }` | `multiplexor` is an `i64` instead of `u16`. |
| `impl defmt::Format for CanError` | Remove it. `impl_defmt` generates it now. |
| `f32::from(foo)` or `foo.into()` for the enum of a signal with a factor or offset | Use `foo.phys_val()`. If you passed the result to `set_foo_raw_val()`, use `set_foo(Foo::On)` instead. |
| `bool::from(foo)`, `foo()` or `set_foo()` for an inverted bit, e.g. with factor -1 and offset 1 | Use `foo.phys_val()`, `foo_phys_val()` or `set_foo_phys_val()`, and remove your own inversion. `foo_raw_val()` still returns the raw bit. |
| `bool` for a single bit with physical values other than 0 and 1 | Use the number, e.g. 0 or 100 with a factor of 100. |
| `f32` for a signal that needs more precision, e.g. with over 21 bits | Use `f64`. |
| Enum variants of numbers with a sign, e.g. `X40C` for `-40 C` | Use `Minus40C`. `+5V` and `-5V` are now `Plus5v` and `Minus5v`. |
| Enum variants of different descriptions with the same Rust name | All but the first have a number. |
| Names that need Rust 2021 or older, e.g. the signal `Gen` | Use `xgen()`. |
| Lint warnings in the generated code | It has no `#[allow(...)]` lists anymore. [Allow stricter lints](https://github.com/oxibus/dbc-codegen/blob/v0.5.0/README.md#project-setup) for your module. |
| Unused `mut` before `foo_multiplexed()` | Remove `mut`. The method takes `&self` now. |

**3. Check what the compiler cannot report.** Skip everything that your DBC file does not have:

- **All setters**
  - They round to the nearest raw value instead of dropping the rest.
  - They return an error if the value does not fit into the signal, instead of storing a wrong one.
- **Limits of `[0|0]`** mean that there are none. The `*_MIN` and `*_MAX` constants are no longer 0.
- **Inverted bits:** `new()` stores the opposite bit for the same argument, so check all parameters named `*_phys_val`. The value in `Foo::Other(bool)` and the `Debug` output are also the opposite.
- **Signed single bits** return `true` if the bit is set, instead of always `false`.
- **Enums**
  - If the signal has a factor or offset, `set_foo(Foo::On)` and `new()` store the described raw value. Remove any workaround.
  - Described values are accepted even if they are outside of the DBC range.
  - Variants for several values, e.g. `Reserved(u8)`, hold the raw value. Setting one to a value without this description is an error.
- **Multiplexed signals**
  - `set_m0()`, `set_m1()`, etc. replace the multiplexed signals instead of combining them with the current ones. Set all signals in one value, or change the one returned by `foo_multiplexed()`.
  - If the multiplexor has a factor or offset, these setters store the index as the raw value.
  - With `padding_bit_value(true)`, new multiplexed values start with all bits set, same as messages.
  - With `impl_serde`, multiplexed types use `serde_bytes`, which can change binary formats. JSON stays the same.
- **`SIG_VALTYPE_`:** these signals are read and written as IEEE 754 floats instead of integers, and have no enum.
- **IDs over 11 bits** without the extended flag are `Id::Extended`.
- **`GenMsgCycleTime`:** `MESSAGE_CYCLE_TIME_MS` is also generated from the default of the DBC file, unless it is 0.
- **`embedded_can::Frame::new_remote()`** returns `None` instead of a panic.

**4. Fix DBC files that are now an error.** Before, these resulted in wrong or missing code:

- Several messages with the same ID, or IDs over 29 bits without the extended flag
- Several or nested multiplexors, or multiplexed signals without one
- Multiplexed signals with an index that the multiplexor cannot have
- Signals with reversed ranges, over 256 values, or no possible value in `SG_MUL_VAL_`
- Signals of 0 or more than 64 bits, or with a factor or offset that is infinite or too large
- Float signals with a wrong size, or used as a multiplexor

### Added

- show where and why parsing a DBC file failed ([#241](https://github.com/oxibus/dbc-codegen/pull/241))
- implement `defmt::Format` for `CanError`, by Maarten de Vries and Yuri Astrakhan ([#240](https://github.com/oxibus/dbc-codegen/pull/240))
- add physical value accessors to enum signals ([#237](https://github.com/oxibus/dbc-codegen/pull/237))
- support IEEE 754 float signals ([#230](https://github.com/oxibus/dbc-codegen/pull/230))
- derive `Clone` and `Copy` for `Messages` and multiplexed types ([#233](https://github.com/oxibus/dbc-codegen/pull/233))
- share `CanError` between several DBC files ([#232](https://github.com/oxibus/dbc-codegen/pull/232))

### Changed

- [**breaking**] generate native shift/mask signal accessors instead of `bitvec` ([#218](https://github.com/oxibus/dbc-codegen/pull/218))
- [**breaking**] rename the `_Other` enum variant to `Other` ([#239](https://github.com/oxibus/dbc-codegen/pull/239))
- [**breaking**] name the signal in errors, and read multiplexors without `&mut` ([#247](https://github.com/oxibus/dbc-codegen/pull/247))
- [**breaking**] make the signal names in errors optional ([#256](https://github.com/oxibus/dbc-codegen/pull/256))
- [**breaking**] convert scaled and inverted enums with `phys_val()` instead of `From` ([#255](https://github.com/oxibus/dbc-codegen/pull/255))

### Performance

- skip float range checks that can never fail ([#254](https://github.com/oxibus/dbc-codegen/pull/254))
- write enum signals once, fix the upgrade notes, and update dependencies ([#252](https://github.com/oxibus/dbc-codegen/pull/252))

### Fixed

- round integer signals, and accept the values of getters at the limits ([#243](https://github.com/oxibus/dbc-codegen/pull/243))
- [**breaking**] generate valid and distinct names for all signals and values ([#246](https://github.com/oxibus/dbc-codegen/pull/246))
- [**breaking**] apply the factor and offset of single-bit signals ([#244](https://github.com/oxibus/dbc-codegen/pull/244))
- [**breaking**] report repeated message IDs and other invalid DBC input ([#245](https://github.com/oxibus/dbc-codegen/pull/245))
- read Windows-1252 files with a warning, keep the output on errors, use default cycle times ([#248](https://github.com/oxibus/dbc-codegen/pull/248))
- update `can-dbc` to v12 to support more DBC files ([#250](https://github.com/oxibus/dbc-codegen/pull/250))
- update `can-dbc` to v11 to generate correct message IDs ([#242](https://github.com/oxibus/dbc-codegen/pull/242))
- [**breaking**] do not silently skip signals with extended multiplexing ([#236](https://github.com/oxibus/dbc-codegen/pull/236))
- [**breaking**] replace multiplexed signals instead of merging them ([#235](https://github.com/oxibus/dbc-codegen/pull/235))
- round scaled values to the nearest raw value ([#229](https://github.com/oxibus/dbc-codegen/pull/229))
- treat `[0|0]` as unspecified signal limits ([#228](https://github.com/oxibus/dbc-codegen/pull/228))
- generate unique names if DBC names clash ([#234](https://github.com/oxibus/dbc-codegen/pull/234))
- treat value descriptions as raw values when setting enum signals ([#238](https://github.com/oxibus/dbc-codegen/pull/238))
- treat multiplexor indexes as raw values and avoid name clashes ([#226](https://github.com/oxibus/dbc-codegen/pull/226))
- [**breaking**] read and write inverted and signed single-bit signals correctly ([#231](https://github.com/oxibus/dbc-codegen/pull/231))
- use `Self::MESSAGE_ID` instead of `self.id()` in generated code ([#227](https://github.com/oxibus/dbc-codegen/pull/227))
- generate code without default lint warnings instead of allowing them ([#225](https://github.com/oxibus/dbc-codegen/pull/225))
- handle values, limits and offsets that do not fit into the signal type ([#222](https://github.com/oxibus/dbc-codegen/pull/222))
- generated code for scaled signed enums and negative factors ([#220](https://github.com/oxibus/dbc-codegen/pull/220))

### Other

- leave all formatting of generated code to `prettyplease` ([#253](https://github.com/oxibus/dbc-codegen/pull/253))
- add upgrade notes for v0.5, and document missing options ([#249](https://github.com/oxibus/dbc-codegen/pull/249))
- declare all dependencies in the workspace ([#251](https://github.com/oxibus/dbc-codegen/pull/251))
- *(deps)* bump rust-toolchain from 1.97.0 to 1.101.0 ([#224](https://github.com/oxibus/dbc-codegen/pull/224))
- pin the Rust version in rust-toolchain.toml ([#223](https://github.com/oxibus/dbc-codegen/pull/223))
- *(deps)* bump the all-cargo-version-updates group across 1 directory with 3 updates ([#219](https://github.com/oxibus/dbc-codegen/pull/219))
- *(deps)* bump approx from 0.5.1 to 0.7.0 in the all-cargo-version-updates group across 1 directory ([#214](https://github.com/oxibus/dbc-codegen/pull/214))
- fix security audit on Dependabot pushes ([#215](https://github.com/oxibus/dbc-codegen/pull/215))
- cargo update, fix serde_json advisories ([#213](https://github.com/oxibus/dbc-codegen/pull/213))

## [0.4.0](https://github.com/oxibus/dbc-codegen/compare/v0.3.0...v0.4.0) - 2026-09-22

### Added

- *(fuzz)* make fuzz compile/run ([#140](https://github.com/oxibus/dbc-codegen/pull/140))
- optional padding bit value ([#184](https://github.com/oxibus/dbc-codegen/pull/184))
- add `DBC_FILE_NAME` + ver, proper code formatting ([#131](https://github.com/oxibus/dbc-codegen/pull/131))
- [**breaking**] streamline DBC code generation and file writing ([#128](https://github.com/oxibus/dbc-codegen/pull/128))

### Fixed

- support large min/max values without precision loss ([#152](https://github.com/oxibus/dbc-codegen/pull/152))
- handle duplicate signal names ([#126](https://github.com/oxibus/dbc-codegen/pull/126))
- handle empty relevant msgs in from_can_message ([#125](https://github.com/oxibus/dbc-codegen/pull/125))
- fix typo
- fix formatting errors
- fix factor/offset not getting applied to 0 for unsigned case
- fix duplicate enum names on multiplex messages
- fix issue where signed signals would be rendered as unsigned

### Other

- 2024 edition, bump deps, minor fixes ([#196](https://github.com/oxibus/dbc-codegen/pull/196))
- [pre-commit.ci] pre-commit autoupdate ([#189](https://github.com/oxibus/dbc-codegen/pull/189))
- *(deps)* bump actions/checkout from 6 to 7 in the all-actions-version-updates group across 1 directory ([#191](https://github.com/oxibus/dbc-codegen/pull/191))
- Remove unsafe from generated MESSAGE_ID constants ([#194](https://github.com/oxibus/dbc-codegen/pull/194))
- Generate raw signal getters and setters ([#193](https://github.com/oxibus/dbc-codegen/pull/193))
- Support relation attributes in attribute_structs ([#192](https://github.com/oxibus/dbc-codegen/pull/192))
- Generate enum-typed setters and constructors for signals with value descriptions ([#178](https://github.com/oxibus/dbc-codegen/pull/178))
- Emit MESSAGE_CYCLE_TIME as integer ([#186](https://github.com/oxibus/dbc-codegen/pull/186))
- Generate message size and cycle time consts ([#176](https://github.com/oxibus/dbc-codegen/pull/176))
- Add option to generate typed constants from DBC attributes ([#175](https://github.com/oxibus/dbc-codegen/pull/175))
- update can-dbc ([#181](https://github.com/oxibus/dbc-codegen/pull/181))
- rust ver bump ([#182](https://github.com/oxibus/dbc-codegen/pull/182))
- cleanup clippy, justfile, and proj cleanup ([#180](https://github.com/oxibus/dbc-codegen/pull/180))
- *(deps)* bump the all-cargo-version-updates group across 1 directory with 4 updates ([#172](https://github.com/oxibus/dbc-codegen/pull/172))
- *(deps)* bump codecov/codecov-action from 6 to 7 in the all-actions-version-updates group ([#165](https://github.com/oxibus/dbc-codegen/pull/165))
- *(deps)* bump the all-cargo-version-updates group across 1 directory with 4 updates ([#168](https://github.com/oxibus/dbc-codegen/pull/168))
- *(deps)* bump the all-cargo-version-updates group across 1 directory with 3 updates ([#163](https://github.com/oxibus/dbc-codegen/pull/163))
- *(deps)* bump the all-cargo-version-updates group with 2 updates ([#161](https://github.com/oxibus/dbc-codegen/pull/161))
- *(deps)* bump the all-cargo-version-updates group across 1 directory with 2 updates ([#158](https://github.com/oxibus/dbc-codegen/pull/158))
- *(deps)* bump the all-actions-version-updates group across 1 directory with 2 updates ([#159](https://github.com/oxibus/dbc-codegen/pull/159))
- update expected errors to Rust 1.94 ([#153](https://github.com/oxibus/dbc-codegen/pull/153))
- *(deps)* bump the all-cargo-version-updates group across 1 directory with 2 updates ([#145](https://github.com/oxibus/dbc-codegen/pull/145))
- *(deps)* bump insta from 1.46.2 to 1.46.3 in the all-cargo-version-updates group ([#143](https://github.com/oxibus/dbc-codegen/pull/143))
- upgrade to rust 1.93 stderr ([#142](https://github.com/oxibus/dbc-codegen/pull/142))
- *(deps)* bump the all-cargo-version-updates group across 1 directory with 4 updates ([#141](https://github.com/oxibus/dbc-codegen/pull/141))
- [**breaking**] remove main fn from generated code ([#138](https://github.com/oxibus/dbc-codegen/pull/138))
- make many rendering fn methods on config ([#133](https://github.com/oxibus/dbc-codegen/pull/133))
- *(deps)* bump clap from 4.5.54 to 4.5.55 in the all-cargo-version-updates group ([#134](https://github.com/oxibus/dbc-codegen/pull/134))
- use `quote` crate to handle str escaping ([#132](https://github.com/oxibus/dbc-codegen/pull/132))
- noop - dedup, cleanup, new type abstraction ([#130](https://github.com/oxibus/dbc-codegen/pull/130))
- update shared tests, bump deps, freeze to rust 1.92  ([#127](https://github.com/oxibus/dbc-codegen/pull/127))
- *(deps)* bump can-dbc from 8.0.0 to 8.0.1 in the all-cargo-version-updates group ([#129](https://github.com/oxibus/dbc-codegen/pull/129))
- do not clean lock
- bump dependencies and enable verbose output for release actions ([#120](https://github.com/oxibus/dbc-codegen/pull/120))
- [pre-commit.ci] pre-commit autoupdate ([#119](https://github.com/oxibus/dbc-codegen/pull/119))
- Bump the all-cargo-version-updates group across 1 directory with 2 updates ([#118](https://github.com/oxibus/dbc-codegen/pull/118))
- refactor write functions, improve CI, MSRV ([#116](https://github.com/oxibus/dbc-codegen/pull/116))
- minor code cleanup ([#114](https://github.com/oxibus/dbc-codegen/pull/114))
- generate and compile all .dbc files from test repo ([#113](https://github.com/oxibus/dbc-codegen/pull/113))
- allow generated file to be used with `include!` ([#108](https://github.com/oxibus/dbc-codegen/pull/108))
- Bump the all-cargo-version-updates group across 1 directory with 2 updates ([#111](https://github.com/oxibus/dbc-codegen/pull/111))
- minor justfile fix, editorconfig ([#112](https://github.com/oxibus/dbc-codegen/pull/112))
- Bump actions/cache from 4 to 5 in the all-actions-version-updates group ([#110](https://github.com/oxibus/dbc-codegen/pull/110))
- OxiBUS onboarding cleanup ([#102](https://github.com/oxibus/dbc-codegen/pull/102))
- run `just fmt` to cleanup imports ([#107](https://github.com/oxibus/dbc-codegen/pull/107))
- Bump the all-cargo-version-updates group across 1 directory with 9 updates ([#106](https://github.com/oxibus/dbc-codegen/pull/106))
- upgrade to can-dbc v8 ([#101](https://github.com/oxibus/dbc-codegen/pull/101))
- Bump actions/checkout from 1 to 6 in the all-actions-version-updates group ([#104](https://github.com/oxibus/dbc-codegen/pull/104))
- *(CI)* minor CI updates, automate dependabot ([#103](https://github.com/oxibus/dbc-codegen/pull/103))
- Add optional defmt::Format support for generated types
- Merge pull request #85 from inomotech-foss/fix-mux-msg-id
- Use message name instead of self
- Generate embedded_can::Frame trait for each frame
- Represent CAN message IDs as embedded_can::Id to support extended IDs
- Fix issue with decoding signed values of non-standard length
- revert change to Cargo.toml, not necessary
- address clippy's concerns (thanks clippy), enhance comments
- make can-messages dependency optional so it doesn't pull in std
- reduce diff against main
- handle more edge cases, use i128 as the maximum type
- reorder lines to match signals
- drop symlink in favor of copy so it works on Windows
- revert because I missed the case of check_ranges being false
- add tests, edge cases where the min/max is way less than signal width
- clean up warning
- add unsigned to the name, add test case
- change signal logic to handle negative factors, add tests
- Bump rustc to latest stable, 1.78
- Merge pull request #68 from projectgus/tweaks/codegen_warnings
- Rename .envrc for non-Nix users, add note in README
- dont assign signed integers to unsigned integers
- Update README
- Fix clippy warnings
- Use checked_sub(offset) for set_signal methods
- Don't treat signals as floats if factor is integer
- Add flag to impl std Error
- Tweak docs and optional features
- Make feature-gated impls configurable
