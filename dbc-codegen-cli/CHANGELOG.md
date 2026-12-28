# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.5.0](https://github.com/oxibus/dbc-codegen/compare/v0.4.0...v0.5.0) - 2026-12-28

The generated code has breaking changes, so follow the [upgrade notes](https://github.com/oxibus/dbc-codegen/blob/v0.5.0/CHANGELOG.md#upgrading-from-04) after generating it again. The command line arguments are the same.

- Files that are not valid UTF-8 are read as Windows-1252, with a warning.
- If there is an error, the existing output file is not changed.
- Parsing errors show the location in the DBC file.

### Added

- [**breaking**] make signal names in errors optional ([#256](https://github.com/oxibus/dbc-codegen/pull/256))
- [**breaking**] convert scaled and inverted enums with `phys_val()` instead of `From` ([#255](https://github.com/oxibus/dbc-codegen/pull/255))
- implement `defmt::Format` for `CanError` ([#240](https://github.com/oxibus/dbc-codegen/pull/240))
- add physical value accessors to enum signals ([#237](https://github.com/oxibus/dbc-codegen/pull/237))
- support IEEE 754 float signals ([#230](https://github.com/oxibus/dbc-codegen/pull/230))
- share `CanError` between several DBC files ([#232](https://github.com/oxibus/dbc-codegen/pull/232))
- [**breaking**] generate native shift/mask signal accessors instead of `bitvec` ([#218](https://github.com/oxibus/dbc-codegen/pull/218))

### Fixed

- round integer signals, and accept the values of getters at the limits ([#243](https://github.com/oxibus/dbc-codegen/pull/243))
- [**breaking**] generate valid and distinct names for all signals and values ([#246](https://github.com/oxibus/dbc-codegen/pull/246))
- read Windows-1252 files with a warning, keep the output on errors, use default cycle times ([#248](https://github.com/oxibus/dbc-codegen/pull/248))
- [**breaking**] do not silently skip signals with extended multiplexing ([#236](https://github.com/oxibus/dbc-codegen/pull/236))
- [**breaking**] replace multiplexed signals instead of merging them ([#235](https://github.com/oxibus/dbc-codegen/pull/235))
- round scaled values to the nearest raw value ([#229](https://github.com/oxibus/dbc-codegen/pull/229))
- treat `[0|0]` as unspecified signal limits ([#228](https://github.com/oxibus/dbc-codegen/pull/228))
- treat value descriptions as raw values when setting enum signals ([#238](https://github.com/oxibus/dbc-codegen/pull/238))
- generate code without default lint warnings instead of allowing them ([#225](https://github.com/oxibus/dbc-codegen/pull/225))

### Other

- write enum signals once, fix the upgrade notes, and update dependencies ([#252](https://github.com/oxibus/dbc-codegen/pull/252))
- add upgrade notes for v0.5, and document missing options ([#249](https://github.com/oxibus/dbc-codegen/pull/249))
- declare all dependencies in the workspace ([#251](https://github.com/oxibus/dbc-codegen/pull/251))
- [**breaking**] rename the `_Other` enum variant to `Other` ([#239](https://github.com/oxibus/dbc-codegen/pull/239))

## [0.4.0](https://github.com/oxibus/dbc-codegen/compare/v0.3.0...v0.4.0) - 2026-09-22

### Added

- [**breaking**] streamline DBC code generation and file writing ([#128](https://github.com/oxibus/dbc-codegen/pull/128))

### Other

- 2024 edition, bump deps, minor fixes ([#196](https://github.com/oxibus/dbc-codegen/pull/196))
- Generate raw signal getters and setters ([#193](https://github.com/oxibus/dbc-codegen/pull/193))
- Support relation attributes in attribute_structs ([#192](https://github.com/oxibus/dbc-codegen/pull/192))
- Generate message size and cycle time consts ([#176](https://github.com/oxibus/dbc-codegen/pull/176))
- Add option to generate typed constants from DBC attributes ([#175](https://github.com/oxibus/dbc-codegen/pull/175))
- cleanup clippy, justfile, and proj cleanup ([#180](https://github.com/oxibus/dbc-codegen/pull/180))
- *(deps)* bump the all-cargo-version-updates group with 2 updates ([#161](https://github.com/oxibus/dbc-codegen/pull/161))
- minor code cleanup ([#114](https://github.com/oxibus/dbc-codegen/pull/114))
- allow generated file to be used with `include!` ([#108](https://github.com/oxibus/dbc-codegen/pull/108))
- OxiBUS onboarding cleanup ([#102](https://github.com/oxibus/dbc-codegen/pull/102))
- run `just fmt` to cleanup imports ([#107](https://github.com/oxibus/dbc-codegen/pull/107))
- Bump the all-cargo-version-updates group across 1 directory with 9 updates ([#106](https://github.com/oxibus/dbc-codegen/pull/106))
- upgrade to can-dbc v8 ([#101](https://github.com/oxibus/dbc-codegen/pull/101))
- make debug_prints configurable
- Merge pull request #68 from projectgus/tweaks/codegen_warnings
- Rename .envrc for non-Nix users, add note in README
- Update README
- Make feature-gated impls configurable
