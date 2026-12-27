#![deny(missing_docs)]
#![deny(clippy::arithmetic_side_effects)]
#![allow(clippy::needless_doctest_main)]
#![cfg_attr(feature = "std", doc = include_str!("../README.md"))]
#![cfg_attr(
    not(feature = "std"),
    doc = "Documentation is only available with the `std` feature."
)]

mod bit_access;
mod feature_config;
mod keywords;
mod names;
mod pad;
mod signal_type;
mod utils;

use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::io::{BufWriter, Write};
use std::path::Path;

use anyhow::{Context, Error, Result, anyhow, bail, ensure};
use can_dbc::ByteOrder::{BigEndian, LittleEndian};
use can_dbc::MultiplexIndicator::{
    MultiplexedSignal, Multiplexor, MultiplexorAndMultiplexedSignal, Plain,
};
use can_dbc::ValueType::{Signed, Unsigned};
use can_dbc::{
    AttributeValue, AttributeValueForRelationType, Dbc, Message, MessageId, Signal,
    SignalExtendedValueType, ValDescription, ValueDescription,
};
use heck::ToSnakeCase;
use quote::ToTokens;
use typed_builder::TypedBuilder;

pub use crate::feature_config::FeatureConfig;
use crate::pad::PadAdapter;
use crate::signal_type::{
    F64_EXACT_BITS, IntSize, ValType, get_described_raw_value, get_float_bits, get_int_limits,
    get_int_scaling, get_scaling_type, get_settable_limits, get_setter_limits, get_signal_limits,
    get_signal_raw_range, has_limits, is_inverted_bit, is_unscaled,
};
use crate::utils::{
    MessageExt as _, SignalExt as _, enum_name, is_screaming_snake_case, is_valid_ident,
    is_valid_type_path, multiplex_enum_name, multiplexed_enum_variant_name,
    multiplexed_enum_variant_wrapper_name, node_field_name, value_variant_name,
};

static ALLOW_DEADCODE: &str = "#[allow(dead_code)]";

/// Code generator configuration. See module-level docs for an example.
#[derive(TypedBuilder)]
#[non_exhaustive]
pub struct Config<'a> {
    /// Name of the dbc-file. Used for generated docs only.
    pub dbc_name: &'a str,

    /// Content of a dbc-file as a UTF-8 string. Use [`can_dbc::decode_cp1252`] or other encodings if needed.
    pub dbc_content: &'a str,

    /// Optional: Print debug info to stderr while generating code. Default: `false`.
    #[builder(default)]
    pub debug_prints: bool,

    /// Optional: `impl Debug` for generated types. Default: `Never`.
    #[builder(default)]
    pub impl_debug: FeatureConfig<'a>,

    /// Optional: `impl defmt::Format` for generated types. Default: `Never`.
    #[builder(default)]
    pub impl_defmt: FeatureConfig<'a>,

    /// Optional: `impl Arbitrary` for generated types. Default: `Never`.
    #[builder(default)]
    pub impl_arbitrary: FeatureConfig<'a>,

    /// Optional: `impl Serialize` and `impl Deserialize` for generated types. Needs the `serde` and `serde_bytes` crates. Default: `Never`.
    #[builder(default)]
    pub impl_serde: FeatureConfig<'a>,

    /// Optional: `impl core::error::Error` for the generated `CanError` type. Default: `Never`.
    #[builder(default)]
    pub impl_error: FeatureConfig<'a>,

    /// Optional: Path of a `CanError` type that was generated from another DBC file, e.g. `crate::powertrain::CanError`.
    /// It is used instead of generating a new one, so that all messages have the same error type.
    /// [`Self::impl_error`] and [`Self::impl_defmt`] do not apply to it, so set them for the other file. Default: `None`.
    #[builder(default, setter(strip_option))]
    pub error_type_path: Option<&'a str>,

    /// Optional: Generate `embedded_can::Frame` impl for each frame. Default: `Always`
    #[builder(default = FeatureConfig::Always)]
    pub impl_embedded_can_frame: FeatureConfig<'a>,

    /// Optional: Validate min and max values in generated signal setters. Default: `Always`
    #[builder(default = FeatureConfig::Always)]
    pub check_ranges: FeatureConfig<'a>,

    /// Optional: Allow dead code in the generated module. Default: `false`.
    #[builder(default)]
    pub allow_dead_code: bool,

    /// Optional: Padding bit value used; set all unused bits to 1 if true else to 0. Default: `false`.
    #[builder(default)]
    pub padding_bit_value: bool,

    /// Optional: User-defined structs populated from DBC attributes.
    /// These are emitted as associated constants in the generated message types.
    /// Default: empty.
    #[builder(default)]
    pub attribute_structs: &'a [AttributeStruct<'a>],
}

/// A user-defined struct that [`Config`] fills from DBC attributes and emits as an
/// associated constant in the generated message type.
#[derive(Debug, Clone)]
pub struct AttributeStruct<'a> {
    /// Fully-qualified path of the target Rust type.
    pub type_path: &'a str,

    /// Base name of the emitted associated constant.
    pub const_name: &'a str,

    /// Whether one constant is emitted per message or per matching signal.
    pub scope: AttributeScope,

    /// Only emit the constant when this attribute has an assigned value on the
    /// scoped object (the message for [`AttributeScope::Message`] or the signal
    /// for [`AttributeScope::Signal`]).
    pub require: &'a str,

    /// The struct fields, written in this order.
    pub fields: &'a [AttributeField<'a>],

    /// Restrict [`AttributeScope::NodeSignal`]/[`AttributeScope::NodeMessage`]
    /// emission to this one node and remove the node name from the generated
    /// const. Set to `None` to keep the default behavior (one constant per
    /// matching node).
    pub for_node: Option<&'a str>,
}

/// Whether an [`AttributeStruct`] is emitted once per message or once per signal.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum AttributeScope {
    /// One const per message (`BO_` attribute).
    Message,
    /// One const per signal (`SG_` attribute).
    Signal,
    /// One const per node related to a message (`BU_BO_REL_` relation attribute).
    NodeMessage,
    /// One const per receiving node of a signal (`BU_SG_REL_` relation attribute).
    NodeSignal,
}

/// One field of an [`AttributeStruct`] and where its value comes from.
#[derive(Debug, Clone)]
pub struct AttributeField<'a> {
    /// The target struct field name.
    pub name: &'a str,
    /// Where the field's value comes from.
    pub source: FieldSource<'a>,
}

/// Source of a generated [`AttributeField`] value.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum FieldSource<'a> {
    /// Value of an attribute on the scoped object: a signal-level attribute in
    /// [`AttributeScope::Signal`] or a message-level attribute in
    /// [`AttributeScope::Message`].
    Attr(&'a str),
    /// Value of a message-level attribute.
    MessageAttr(&'a str),
    /// The signal's raw DBC start bit. [`AttributeScope::Signal`] only.
    StartBit,
    /// The signal's start byte. [`AttributeScope::Signal`] only.
    StartByte,
    /// The signal's width in bits. [`AttributeScope::Signal`] only.
    BitWidth,
    /// The message size in bytes.
    MessageSize,
    /// A literal integer.
    Int(i64),
    /// A literal string.
    Str(&'a str),
    /// The name of the related node.
    /// [`AttributeScope::NodeSignal`] and [`AttributeScope::NodeMessage`] only.
    NodeName,
}

/// Message/signal/node context used to resolve an [`AttributeStruct`]'s fields.
struct AttrTarget<'a> {
    msg: &'a Message,
    dbc: &'a Dbc,
    signal: Option<&'a Signal>,
    node: Option<&'a str>,
}

impl Config<'_> {
    /// Write Rust structs matching DBC input description to `out` buffer
    fn codegen(&self, out: impl Write) -> Result<()> {
        self.validate_attribute_structs()?;
        if let Some(path) = self.error_type_path {
            ensure!(
                // Generic arguments are not possible in imports
                is_valid_type_path(path) && !path.contains('<'),
                "error_type_path: {path:?} is not a valid Rust type path"
            );
        }
        let mut dbc: Dbc = self
            .dbc_content
            .parse()
            .context("could not parse DBC file")?;
        if self.debug_prints {
            eprintln!("{dbc:#?}");
        }
        // DBC internal message containing signals unassigned to any real message
        dbc.messages.retain(|v| {
            v.id != MessageId::IndependentSignals && v.name != "VECTOR__INDEPENDENT_SIG_MSG"
        });
        check_unique_ids(&dbc)?;
        remove_float_descriptions(&mut dbc);
        names::make_names_unique(&mut dbc);
        let mut w = BufWriter::new(out);

        writeln!(
            w,
            "/// The name of the DBC file this code was generated from"
        )?;
        writeln!(w, "#[allow(dead_code)]")?;
        let dbc_name = self.dbc_name.to_token_stream();
        writeln!(w, "pub const DBC_FILE_NAME: &str = {dbc_name};")?;
        writeln!(
            w,
            "/// The version of the DBC file this code was generated from"
        )?;
        writeln!(w, "#[allow(dead_code)]")?;
        let dbc_version = dbc.version.0.to_token_stream();
        writeln!(w, "pub const DBC_FILE_VERSION: &str = {dbc_version};")?;

        writeln!(w, "#[allow(unused_imports)]")?;
        writeln!(w, "use embedded_can::{{Id, StandardId, ExtendedId}};")?;

        if !dbc.messages.is_empty() {
            self.impl_arbitrary.fmt_cfg(&mut w, |w| {
                writeln!(w, "use arbitrary::{{Arbitrary, Unstructured}};")
            })?;
        }

        if let Some(path) = self.error_type_path {
            writeln!(w, "#[allow(unused_imports)]")?;
            writeln!(w, "use {path} as CanError;")?;
        }

        self.impl_serde.fmt_cfg(&mut w, |w| {
            writeln!(w, "use serde::{{Serialize, Deserialize}};")
        })?;

        writeln!(w)?;
        self.render_dbc(&mut w, &dbc)?;
        writeln!(w)?;
        if self.error_type_path.is_none() {
            self.render_error(&mut w)?;
        }
        self.render_arbitrary_helpers(&mut w, &dbc)?;
        writeln!(w)?;

        Ok(())
    }

    fn render_dbc(&self, w: &mut impl Write, dbc: &Dbc) -> Result<()> {
        for msg in &dbc.messages {
            for signal in &msg.signals {
                // Checked before any `ValType::from_signal`, which cannot represent such sizes.
                ensure!(
                    (1..=64).contains(&signal.size),
                    "signal `{}` of message `{}` has {} bits, but only 1 to 64 bits are supported",
                    signal.name,
                    msg.name,
                    signal.size,
                );
                ensure!(
                    signal.factor.is_finite() && signal.offset.is_finite(),
                    "factor or offset of signal `{}` of message `{}` is too large",
                    signal.name,
                    msg.name,
                );
                ensure!(
                    ValType::try_from_signal(signal).is_some(),
                    "scaling signal `{}` of message `{}` overflows a 128-bit integer",
                    signal.name,
                    msg.name,
                );
                if let Some(typ) = ieee_float_type(dbc, msg, signal) {
                    let bits = if typ == ValType::F32 { 32 } else { 64 };
                    ensure!(
                        signal.size == bits && signal.multiplexer_indicator != Multiplexor,
                        "signal `{}` of message `{}` is a {bits}-bit float, so it must have {bits} bits and cannot be a multiplexor",
                        signal.name,
                        msg.name,
                    );
                }
            }
        }
        self.render_root_enum(w, dbc)?;

        for msg in &dbc.messages {
            self.render_message(w, msg, dbc)
                .with_context(|| format!("write message `{}`", msg.name))?;
            writeln!(w)?;
        }

        Ok(())
    }

    fn render_root_enum(&self, w: &mut impl Write, dbc: &Dbc) -> Result<()> {
        writeln!(w, "/// All messages")?;
        self.write_allow_dead_code(w)?;
        writeln!(w, "#[derive(Clone, Copy)]")?;
        self.impl_debug.fmt_attr(w, "derive(Debug)")?;
        self.impl_defmt.fmt_attr(w, "derive(defmt::Format)")?;
        self.impl_serde.fmt_attr(w, "derive(Serialize)")?;
        self.impl_serde.fmt_attr(w, "derive(Deserialize)")?;
        writeln!(w, "pub enum Messages {{")?;
        {
            let mut w = PadAdapter::wrap(w);
            for msg in &dbc.messages {
                writeln!(w, "/// {}", msg.name)?;
                writeln!(w, "{0}({0}),", msg.type_name())?;
            }
        }
        writeln!(w, "}}")?;
        writeln!(w)?;

        self.write_allow_dead_code(w)?;
        writeln!(w, "impl Messages {{")?;
        {
            let mut w = PadAdapter::wrap(w);
            writeln!(w, "/// Read message from CAN frame")?;
            writeln!(w, "#[inline(never)]")?;
            let payload = if dbc.messages.is_empty() {
                "_payload"
            } else {
                "payload"
            };
            writeln!(
                w,
                "pub fn from_can_message(id: Id, {payload}: &[u8]) -> Result<Self, CanError> {{",
            )?;

            {
                let mut w = PadAdapter::wrap(&mut w);
                if dbc.messages.is_empty() {
                    writeln!(w, "Err(CanError::UnknownMessageId(id))")?;
                } else {
                    writeln!(w)?;
                    writeln!(w, "let res = match id {{")?;
                    {
                        let mut w = PadAdapter::wrap(&mut w);
                        for msg in &dbc.messages {
                            writeln!(
                                w,
                                "{0}::MESSAGE_ID => Messages::{0}({0}::try_from(payload)?),",
                                msg.type_name(),
                            )?;
                        }
                        writeln!(w, r"id => return Err(CanError::UnknownMessageId(id)),")?;
                    }
                    writeln!(w, "}};")?;
                    writeln!(w, "Ok(res)")?;
                }
            }

            writeln!(w, "}}")?;
        }
        writeln!(w, "}}")?;
        writeln!(w)?;

        Ok(())
    }

    fn render_message(&self, w: &mut impl Write, msg: &Message, dbc: &Dbc) -> Result<()> {
        check_multiplexing(dbc, msg)?;
        let (id_doc, id_expr) = match msg.id {
            MessageId::Standard(id) => (
                format!("Standard ID: {id} (0x{id:x})"),
                format!("Id::Standard(StandardId::new({id:#x}).unwrap())"),
            ),
            MessageId::Extended(id) => (
                format!("Extended ID: {id} (0x{id:x})"),
                format!("Id::Extended(ExtendedId::new({id:#x}).unwrap())"),
            ),
            MessageId::IndependentSignals => bail!("message `{}` has no CAN ID", msg.name),
        };

        writeln!(w, "/// {}", msg.name)?;
        writeln!(w, "///")?;
        writeln!(w, "/// - {id_doc}")?;
        writeln!(w, "/// - Size: {} bytes", msg.size)?;
        if let Some(transmitter) = &msg.transmitter {
            writeln!(w, "/// - Transmitter: {transmitter}")?;
        }
        if let Some(comment) = dbc.message_comment(msg.id) {
            render_comment(w, comment)?;
        }
        writeln!(w, "#[derive(Clone, Copy)]")?;
        self.impl_serde.fmt_attr(w, "derive(Serialize)")?;
        self.impl_serde.fmt_attr(w, "derive(Deserialize)")?;
        writeln!(w, "pub struct {} {{", msg.type_name())?;
        {
            let mut w = PadAdapter::wrap(w);
            self.impl_serde
                .fmt_attr(&mut w, "serde(with = \"serde_bytes\")")?;
            writeln!(w, "raw: [u8; {}],", msg.size)?;
        }
        writeln!(w, "}}")?;
        writeln!(w)?;

        self.write_allow_dead_code(w)?;
        writeln!(w, "impl {} {{", msg.type_name())?;
        {
            let mut w = PadAdapter::wrap(w);

            writeln!(w, "pub const MESSAGE_ID: embedded_can::Id = {id_expr};")?;
            writeln!(w)?;

            writeln!(w, "pub const MESSAGE_SIZE: usize = {};", msg.size)?;
            writeln!(w)?;

            Self::render_cycle_time(&mut w, msg, dbc)?;

            for signal in &msg.signals {
                let typ = physical_type(dbc, msg, signal);
                if typ != ValType::Bool {
                    let sig = signal.field_name().to_uppercase();
                    let (min, max) = if has_limits(signal) || !is_ieee_float(dbc, msg, signal) {
                        let (min, max) = get_signal_limits(signal, typ).context("signal limits")?;
                        (format!("{min}_{typ}"), format!("{max}_{typ}"))
                    } else {
                        (format!("{typ}::MIN"), format!("{typ}::MAX"))
                    };
                    writeln!(w, "pub const {sig}_MIN: {typ} = {min};")?;
                    writeln!(w, "pub const {sig}_MAX: {typ} = {max};")?;
                }
            }
            writeln!(w)?;

            self.render_attribute_structs(&mut w, msg, dbc)?;

            writeln!(
                w,
                "/// Constructs a new `{}` message from values.",
                msg.name
            )?;
            let args = msg
                .signals
                .iter()
                .filter_map(|signal| {
                    if matches!(signal.multiplexer_indicator, Plain | Multiplexor) {
                        let accessor = accessor_name(dbc, msg, signal);
                        let typ = signal_pub_type(dbc, msg, signal);
                        Some(format!("{accessor}: {typ}"))
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
                .join(", ");
            writeln!(w, "pub fn new({args}) -> Result<Self, CanError> {{")?;
            {
                let mut w = PadAdapter::wrap(&mut w);
                let mutable = if msg.signals.is_empty() { "" } else { "mut " };
                let padding_value = self.padding_byte();
                let size = msg.size;
                // Field names never end with an underscore
                let res = if msg.signals.iter().any(|s| s.field_name() == "res") {
                    "res_"
                } else {
                    "res"
                };
                writeln!(
                    w,
                    "let {mutable}{res} = Self {{ raw: [{padding_value}; {size}] }};"
                )?;
                for signal in &msg.signals {
                    if matches!(signal.multiplexer_indicator, Plain | Multiplexor) {
                        let accessor = accessor_name(dbc, msg, signal);
                        writeln!(w, "{res}.set_{accessor}({accessor})?;")?;
                    }
                }
                writeln!(w, "Ok({res})")?;
            }
            writeln!(w, "}}")?;
            writeln!(w)?;

            writeln!(w, "/// Returns the raw `{}` message payload.", msg.name)?;
            writeln!(w, "pub fn raw(&self) -> &[u8; {}] {{", msg.size)?;
            {
                let mut w = PadAdapter::wrap(&mut w);
                writeln!(w, "&self.raw")?;
            }
            writeln!(w, "}}")?;
            writeln!(w)?;

            for signal in &msg.signals {
                match signal.multiplexer_indicator {
                    Plain => self
                        .render_signal(&mut w, signal, dbc, msg)
                        .with_context(|| format!("write signal impl `{}`", signal.name))?,
                    Multiplexor => {
                        self.render_multiplexor_signal(&mut w, signal, dbc, msg)?;
                    }
                    MultiplexedSignal(_) | MultiplexorAndMultiplexedSignal(_) => {}
                }
            }
        }

        writeln!(w, "}}")?;
        writeln!(w)?;

        let typ = msg.type_name();
        writeln!(w, "impl core::convert::TryFrom<&[u8]> for {typ} {{")?;
        {
            let mut w = PadAdapter::wrap(w);
            writeln!(w, "type Error = CanError;")?;
            writeln!(w)?;
            writeln!(w, "#[inline(always)]")?;
            writeln!(
                w,
                "fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {{",
            )?;
            {
                let mut w = PadAdapter::wrap(&mut w);
                let wrong_size = if msg.size == 0 {
                    "!payload.is_empty()".to_string()
                } else {
                    format!("payload.len() != {}", msg.size)
                };
                writeln!(
                    w,
                    "if {wrong_size} {{ return Err(CanError::InvalidPayloadSize); }}"
                )?;
                writeln!(w, "let mut raw = [0u8; {}];", msg.size)?;
                writeln!(w, "raw.copy_from_slice(&payload[..{}]);", msg.size)?;
                writeln!(w, "Ok(Self {{ raw }})")?;
            }
            writeln!(w, "}}")?;
        }
        writeln!(w, "}}")?;
        writeln!(w)?;

        self.render_embedded_can_frame(w, msg)?;

        self.impl_debug
            .fmt_cfg(&mut *w, |w| render_debug_impl(w, dbc, msg))?;
        self.impl_defmt
            .fmt_cfg(&mut *w, |w| render_defmt_impl(w, dbc, msg))?;
        self.impl_arbitrary
            .fmt_cfg(&mut *w, |w| self.render_arbitrary(w, dbc, msg))?;

        // Files can repeat the descriptions, and the getters and setters use the first ones
        let mut described = HashSet::new();
        let enums_for_this_message = dbc.value_descriptions.iter().filter_map(|x| {
            if let ValueDescription::Signal {
                message_id,
                name,
                value_descriptions,
            } = x
            {
                if *message_id != msg.id || !described.insert(name) {
                    return None;
                }
                dbc.signal_by_name(*message_id, name)
                    .map(|v| (v, value_descriptions))
            } else {
                None
            }
        });
        for (signal, variants) in enums_for_this_message {
            self.write_enum(w, signal, msg, variants.as_slice())?;
        }

        let multiplexor_signal = msg
            .signals
            .iter()
            .find(|s| s.multiplexer_indicator == Multiplexor);

        if let Some(multiplexor_signal) = multiplexor_signal {
            self.render_multiplexor_enums(w, dbc, msg, multiplexor_signal)?;
        }

        Ok(())
    }

    /// Validate the [`AttributeStruct`] specs.
    fn validate_attribute_structs(&self) -> Result<()> {
        for spec in self.attribute_structs {
            // Require SCREAMING_SNAKE_CASE to guarantee that the name never collides
            // with a generated method (all `snake_case`).
            ensure!(
                is_screaming_snake_case(spec.const_name),
                "attribute_structs: 'const_name' {:?} must be SCREAMING_SNAKE_CASE",
                spec.const_name
            );
            ensure!(
                is_valid_type_path(spec.type_path),
                "attribute_structs: 'type_path' {:?} for {:?} is not a valid Rust type path",
                spec.type_path,
                spec.const_name
            );
            ensure!(
                !spec.require.is_empty(),
                "attribute_structs: 'require' must not be empty for {:?}",
                spec.const_name
            );
            ensure!(
                !spec.fields.is_empty(),
                "attribute_structs: {:?} declares no fields",
                spec.const_name
            );

            let has_signal = matches!(
                spec.scope,
                AttributeScope::Signal | AttributeScope::NodeSignal
            );
            let has_node = matches!(
                spec.scope,
                AttributeScope::NodeSignal | AttributeScope::NodeMessage
            );
            if let Some(for_node) = spec.for_node {
                ensure!(
                    !for_node.is_empty(),
                    "attribute_structs: 'for_node' must not be empty for {:?}",
                    spec.const_name
                );
                ensure!(
                    has_node,
                    "attribute_structs: {:?} sets 'for_node' but its scope has no associated \
                     node (scope must be NodeSignal or NodeMessage)",
                    spec.const_name
                );
            }
            let mut seen = BTreeSet::new();
            for field in spec.fields {
                ensure!(
                    is_valid_ident(field.name),
                    "attribute_structs: field name {:?} in {:?} is not a valid Rust identifier",
                    field.name,
                    spec.const_name
                );
                ensure!(
                    seen.insert(field.name),
                    "attribute_structs: duplicate field {:?} in {:?}",
                    field.name,
                    spec.const_name
                );
                if !has_signal {
                    ensure!(
                        !matches!(
                            field.source,
                            FieldSource::StartBit | FieldSource::StartByte | FieldSource::BitWidth
                        ),
                        "attribute_structs: field {:?} of {:?} uses a signal-only source \
                         (StartBit/StartByte/BitWidth) but the struct has no associated signal",
                        field.name,
                        spec.const_name
                    );
                }
                if !has_node {
                    ensure!(
                        !matches!(field.source, FieldSource::NodeName),
                        "attribute_structs: field {:?} of {:?} uses NodeName but the struct has \
                         no associated node (scope must be NodeSignal or NodeMessage)",
                        field.name,
                        spec.const_name
                    );
                }
            }
        }
        Ok(())
    }

    /// Emit the configured [`AttributeStruct`]s as associated constants.
    fn render_attribute_structs(&self, w: &mut impl Write, msg: &Message, dbc: &Dbc) -> Result<()> {
        if self.attribute_structs.is_empty() {
            return Ok(());
        }

        // Track every associated item already emitted for this message type so
        // that colliding const names are rejected here instead of producing code
        // that fails to build. Using a BTree to ensure deterministic output.
        let mut used: BTreeSet<String> = BTreeSet::new();
        for name in ["MESSAGE_ID", "MESSAGE_SIZE", "MESSAGE_CYCLE_TIME_MS"] {
            used.insert(name.to_string());
        }
        for signal in &msg.signals {
            if ValType::from_signal(signal) != ValType::Bool {
                let sig = signal.field_name().to_uppercase();
                used.insert(format!("{sig}_MIN"));
                used.insert(format!("{sig}_MAX"));
            }
        }

        for spec in self.attribute_structs {
            match spec.scope {
                AttributeScope::Message => {
                    if dbc.message_attribute(msg.id, spec.require).is_none() {
                        continue;
                    }
                    Self::render_attribute_struct(
                        w,
                        spec,
                        spec.const_name,
                        &AttrTarget {
                            msg,
                            dbc,
                            signal: None,
                            node: None,
                        },
                        &mut used,
                    )?;
                }
                AttributeScope::Signal => {
                    for signal in &msg.signals {
                        if dbc
                            .signal_attribute(msg.id, &signal.name, spec.require)
                            .is_none()
                        {
                            continue;
                        }
                        let name =
                            format!("{}_{}", signal.field_name().to_uppercase(), spec.const_name);
                        Self::render_attribute_struct(
                            w,
                            spec,
                            &name,
                            &AttrTarget {
                                msg,
                                dbc,
                                signal: Some(signal),
                                node: None,
                            },
                            &mut used,
                        )?;
                    }
                }
                AttributeScope::NodeSignal => {
                    for signal in &msg.signals {
                        for node in &signal.receivers {
                            if spec.for_node.is_some_and(|target| node != target) {
                                continue;
                            }
                            if node_relation_attribute(
                                dbc,
                                node,
                                msg.id,
                                Some(&signal.name),
                                spec.require,
                            )
                            .is_none()
                            {
                                continue;
                            }
                            let name = if spec.for_node.is_some() {
                                format!(
                                    "{}_{}",
                                    signal.field_name().to_uppercase(),
                                    spec.const_name
                                )
                            } else {
                                let node_ident = node_field_name(node).to_uppercase();
                                format!(
                                    "{}_{node_ident}_{}",
                                    signal.field_name().to_uppercase(),
                                    spec.const_name
                                )
                            };
                            Self::render_attribute_struct(
                                w,
                                spec,
                                &name,
                                &AttrTarget {
                                    msg,
                                    dbc,
                                    signal: Some(signal),
                                    node: Some(node),
                                },
                                &mut used,
                            )?;
                        }
                    }
                }
                AttributeScope::NodeMessage => {
                    for node in &dbc.nodes {
                        if spec.for_node.is_some_and(|target| node.0 != target) {
                            continue;
                        }
                        if node_relation_attribute(dbc, &node.0, msg.id, None, spec.require)
                            .is_none()
                        {
                            continue;
                        }
                        let name = if spec.for_node.is_some() {
                            spec.const_name.to_string()
                        } else {
                            format!(
                                "{}_{}",
                                node_field_name(&node.0).to_uppercase(),
                                spec.const_name
                            )
                        };
                        Self::render_attribute_struct(
                            w,
                            spec,
                            &name,
                            &AttrTarget {
                                msg,
                                dbc,
                                signal: None,
                                node: Some(&node.0),
                            },
                            &mut used,
                        )?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Emit a single struct constant.
    fn render_attribute_struct(
        w: &mut impl Write,
        spec: &AttributeStruct<'_>,
        const_name: &str,
        target: &AttrTarget<'_>,
        used: &mut BTreeSet<String>,
    ) -> Result<()> {
        ensure!(
            used.insert(const_name.to_string()),
            "attribute_structs: generated const '{const_name}' on message {:?} collides with \
             another const. Use a distinct 'const_name'.",
            target.msg.name
        );

        let mut fields = Vec::with_capacity(spec.fields.len());
        for field in spec.fields {
            let lit = resolve_field_source(&field.source, target).ok_or_else(|| {
                anyhow!(
                    "attribute_structs: const '{const_name}' field {:?} has no value in the DBC \
                     and no default (source: {:?})",
                    field.name,
                    field.source
                )
            })?;
            fields.push((field.name, lit));
        }

        let ty = spec.type_path;
        writeln!(w, "/// Generated from DBC attributes `{}`", spec.require)?;
        writeln!(w, "pub const {const_name}: {ty} = {ty} {{")?;
        {
            let mut w = PadAdapter::wrap(w);
            for (name, lit) in fields {
                writeln!(w, "{name}: {lit},")?;
            }
        }
        writeln!(w, "}};")?;
        writeln!(w)?;
        Ok(())
    }

    /// Emit the cycle time as a constant for messages that have one.
    fn render_cycle_time(w: &mut impl Write, msg: &Message, dbc: &Dbc) -> Result<()> {
        let Some(ms) = message_cycle_time_ms(dbc, msg.id) else {
            return Ok(());
        };
        writeln!(w, "pub const MESSAGE_CYCLE_TIME_MS: u32 = {ms};")?;
        Ok(())
    }

    fn render_signal(
        &self,
        w: &mut impl Write,
        signal: &Signal,
        dbc: &Dbc,
        msg: &Message,
    ) -> Result<()> {
        let fn_name = signal.field_name();
        let accessor = accessor_name(dbc, msg, signal);
        let kind = value_kind(&accessor, &fn_name);
        writeln!(w, "/// Returns the {kind} of `{}`.", signal.name)?;
        if let Some(comment) = dbc.signal_comment(msg.id, &signal.name) {
            render_comment(w, comment)?;
        }
        writeln!(w, "///")?;
        if has_limits(signal) {
            writeln!(w, "/// - Min: {}", signal.min)?;
            writeln!(w, "/// - Max: {}", signal.max)?;
        } else {
            writeln!(w, "/// - Min/Max: Not specified")?;
        }
        if signal.unit.is_empty() {
            writeln!(w, "/// - Unit: Not specified")?;
        } else {
            writeln!(w, "/// - Unit: {:?}", signal.unit)?;
        }
        if signal.receivers.is_empty() {
            writeln!(w, "/// - Receivers: Vector__XXX")?;
        } else {
            writeln!(w, "/// - Receivers: {}", signal.receivers.join(", "))?;
        }

        let variants = dbc.value_descriptions_for_signal(msg.id, &signal.name);
        if variants.is_none() {
            writeln!(w, "/// - Factor: {}", signal.factor)?;
            writeln!(w, "/// - Offset: {}", signal.offset)?;
        }
        writeln!(w, "#[inline(always)]")?;
        if let Some(variants) = variants {
            let type_name = enum_name(msg, signal);
            let variants = enum_variants(variants, signal);

            writeln!(w, "pub fn {fn_name}(&self) -> {type_name} {{")?;
            {
                let mut w = PadAdapter::wrap(w);

                let other = format!("{type_name}::Other(self.{fn_name}_phys_val())");
                if variants.is_empty() {
                    writeln!(w, "{other}")?;
                } else {
                    // Value descriptions list raw values, so they must not be compared to the physical one
                    writeln!(w, "match self.{fn_name}_raw_val() {{")?;
                    {
                        let mut w = PadAdapter::wrap(&mut w);
                        for variant in &variants {
                            let name = &variant.name;
                            match &variant.values {
                                DescribedValues::Single(value) => {
                                    writeln!(w, "{value} => {type_name}::{name},")?;
                                }
                                DescribedValues::Several(values) => {
                                    let pattern = any_of_pattern(values);
                                    writeln!(w, "v @ {pattern} => {type_name}::{name}(v),")?;
                                }
                            }
                        }
                        writeln!(w, "_ => {other},")?;
                    }
                    writeln!(w, "}}")?;
                }
            }
            writeln!(w, "}}")?;
            writeln!(w)?;

            writeln!(
                w,
                "/// Returns the physical value of `{}`, even if the raw value has a description.",
                signal.name
            )?;
            writeln!(w, "///")?;
            writeln!(w, "/// - Factor: {}", signal.factor)?;
            writeln!(w, "/// - Offset: {}", signal.offset)?;
            writeln!(w, "#[inline(always)]")?;
            let typ = ValType::from_signal(signal);
            writeln!(w, "pub fn {fn_name}_phys_val(&self) -> {typ} {{")?;
            {
                let mut w = PadAdapter::wrap(w);
                signal_from_payload(&mut w, signal, msg).context("signal from payload")?;
            }
            writeln!(w, "}}")?;
            writeln!(w)?;
        } else {
            let typ = physical_type(dbc, msg, signal);
            writeln!(w, "pub fn {accessor}(&self) -> {typ} {{")?;
            {
                let mut w = PadAdapter::wrap(w);
                if is_ieee_float(dbc, msg, signal) {
                    ieee_float_from_payload(&mut w, signal, msg, typ)
                } else {
                    signal_from_payload(&mut w, signal, msg)
                }
                .context("signal from payload")?;
            }
            writeln!(w, "}}")?;
            writeln!(w)?;
        }

        render_raw_accessors(w, signal, msg)?;

        self.render_set_signal(w, signal, dbc, msg)?;

        Ok(())
    }

    fn render_set_signal(
        &self,
        w: &mut impl Write,
        signal: &Signal,
        dbc: &Dbc,
        msg: &Message,
    ) -> Result<()> {
        // To avoid accidentally changing the multiplexor value without changing
        // the signals accordingly this fn is kept private for multiplexors.
        let visibility = if signal.multiplexer_indicator == Multiplexor {
            ""
        } else {
            "pub "
        };

        let field = signal.field_name();
        let accessor = accessor_name(dbc, msg, signal);
        let typ = physical_type(dbc, msg, signal);
        let param_type = signal_pub_type(dbc, msg, signal);
        let variants = signal_variants(dbc, msg, signal);

        let kind = value_kind(&accessor, &field);
        writeln!(w, "/// Sets the {kind} of `{}`.", signal.name)?;
        writeln!(w, "#[inline(always)]")?;
        writeln!(
            w,
            "{visibility}fn set_{accessor}(&mut self, value: {param_type}) -> Result<(), CanError> {{",
        )?;
        {
            let mut w = PadAdapter::wrap(w);
            if let Some(variants) = variants {
                render_set_variant(&mut w, signal, msg, variants)?;
            } else {
                self.render_set_signal_body(&mut w, signal, dbc, msg)?;
            }
        }
        writeln!(w, "}}")?;
        writeln!(w)?;

        if variants.is_some() {
            writeln!(w, "/// Sets the physical value of `{}`.", signal.name)?;
            writeln!(w, "#[inline(always)]")?;
            writeln!(
                w,
                "pub fn set_{field}_phys_val(&mut self, value: {typ}) -> Result<(), CanError> {{",
            )?;
            {
                let mut w = PadAdapter::wrap(w);
                self.render_set_signal_body(&mut w, signal, dbc, msg)?;
            }
            writeln!(w, "}}")?;
            writeln!(w)?;
        }

        Ok(())
    }

    fn render_set_signal_body(
        &self,
        w: &mut impl Write,
        signal: &Signal,
        dbc: &Dbc,
        msg: &Message,
    ) -> Result<()> {
        let physical_typ = physical_type(dbc, msg, signal);
        // Without limits, `signal_to_payload` still checks that the value fits into the signal
        let has_check = physical_typ != ValType::Bool && has_limits(signal);
        if has_check {
            if let FeatureConfig::Gated(gate) = self.check_ranges {
                writeln!(w, r"#[cfg(feature = {gate:?})]")?;
            }

            if let FeatureConfig::Gated(..) | FeatureConfig::Always = self.check_ranges {
                let typ = physical_typ;
                let (min, max) = if is_ieee_float(dbc, msg, signal) {
                    get_signal_limits(signal, typ)
                } else {
                    get_setter_limits(signal, typ)
                }
                .context("signal limits")?;
                writeln!(w, "if !({min}_{typ}..={max}_{typ}).contains(&value) {{")?;

                {
                    let mut w = PadAdapter::wrap(&mut *w);
                    writeln!(w, "return Err({});", out_of_range_error(msg, signal))?;
                }

                writeln!(w, r"}}")?;
            }
        }
        if is_ieee_float(dbc, msg, signal) {
            return ieee_float_to_payload(w, signal, msg, physical_typ);
        }
        let range_checked = has_check && matches!(self.check_ranges, FeatureConfig::Always);
        signal_to_payload(&mut *w, signal, msg, range_checked).context("signal to payload")?;

        Ok(())
    }

    fn render_multiplexor_signal(
        &self,
        w: &mut impl Write,
        signal: &Signal,
        dbc: &Dbc,
        msg: &Message,
    ) -> Result<()> {
        render_raw_accessors(w, signal, msg)?;

        let field = signal.field_name();
        let typ = multiplex_enum_name(msg, signal)?;
        writeln!(
            w,
            "/// Selects the active multiplexed sub-message for `{}`.",
            signal.name
        )?;
        writeln!(
            w,
            "pub fn {field}_multiplexed(&self) -> Result<{typ}, CanError> {{"
        )?;

        let multiplexed_signals = multiplexed_signals(dbc, msg, signal)?;

        {
            let mut w = PadAdapter::wrap(w);
            writeln!(w, "match self.{}_raw_val() {{", signal.field_name())?;

            {
                let mut w = PadAdapter::wrap(&mut w);
                for idx in multiplexed_signals.keys() {
                    writeln!(
                        w,
                        "{idx} => Ok({enum_name}::{multiplexed_wrapper_name}({multiplexed_name}{{ raw: self.raw }})),",
                        enum_name = multiplex_enum_name(msg, signal)?,
                        multiplexed_wrapper_name = multiplexed_enum_variant_wrapper_name(*idx),
                        multiplexed_name = multiplexed_enum_variant_name(msg, signal, *idx)?,
                    )?;
                }
                let to_i64 = match ValType::from_signal_int(signal) {
                    ValType::SignedInt(IntSize::Size64) => "index",
                    ValType::UnsignedInt(IntSize::Size64) => {
                        "i64::try_from(index).unwrap_or(i64::MAX)"
                    }
                    _ => "index.into()",
                };
                writeln!(
                    w,
                    "index => Err(CanError::InvalidMultiplexor {{ message_id: {}::MESSAGE_ID, multiplexor: {to_i64} }}),",
                    msg.type_name(),
                )?;
            }

            writeln!(w, "}}")?;
        }
        writeln!(w, "}}")?;

        self.render_set_signal(w, signal, dbc, msg)?;

        for (switch_index, signals) in &multiplexed_signals {
            render_set_signal_multiplexer(w, signal, msg, *switch_index, signals)?;
        }

        Ok(())
    }

    fn write_enum(
        &self,
        w: &mut impl Write,
        signal: &Signal,
        msg: &Message,
        variants: &[ValDescription],
    ) -> Result<()> {
        let type_name = enum_name(msg, signal);
        let signal_ty = ValType::from_signal(signal);

        let variants = enum_variants(variants, signal);

        writeln!(w, "/// Defined values for {}", signal.name)?;
        self.write_allow_dead_code(w)?;
        writeln!(w, "#[derive(Clone, Copy, PartialEq)]")?;
        self.impl_debug.fmt_attr(w, "derive(Debug)")?;
        self.impl_defmt.fmt_attr(w, "derive(defmt::Format)")?;
        self.impl_serde.fmt_attr(w, "derive(Serialize)")?;
        self.impl_serde.fmt_attr(w, "derive(Deserialize)")?;
        writeln!(w, "pub enum {type_name} {{")?;
        {
            let mut w = PadAdapter::wrap(w);
            for EnumVariant {
                name,
                description,
                is_renamed,
                values,
            } in &variants
            {
                if *is_renamed {
                    writeln!(w, "/// Renamed from {description:?} to avoid a name clash.")?;
                }
                match values {
                    DescribedValues::Single(_) => writeln!(w, "{name},")?,
                    DescribedValues::Several(_) => {
                        writeln!(
                            w,
                            "/// The raw value, because several values have this description."
                        )?;
                        writeln!(w, "{name}({}),", ValType::from_signal_int(signal))?;
                    }
                }
            }
            writeln!(
                w,
                "/// The physical value, if the raw value has no description."
            )?;
            writeln!(w, "Other({signal_ty}),")?;
        }
        writeln!(w, "}}")?;
        writeln!(w)?;

        // Variants stand for raw values, while the result and `Other` are physical ones
        let is_bool = signal_ty == ValType::Bool;
        let is_inverted = is_inverted_bit(signal);
        let is_scaled = !is_bool && !is_unscaled(signal) && !variants.is_empty();
        writeln!(w, "impl From<{type_name}> for {signal_ty} {{")?;
        {
            let mut w = PadAdapter::wrap(w);
            writeln!(w, "fn from(val: {type_name}) -> {signal_ty} {{")?;
            {
                let mut w = PadAdapter::wrap(&mut w);
                let assign = if is_scaled {
                    format!("let signal: {} = ", ValType::from_signal_int(signal))
                } else {
                    String::new()
                };
                writeln!(w, "{assign}match val {{")?;
                {
                    let mut w = PadAdapter::wrap(&mut w);
                    for EnumVariant { name, values, .. } in &variants {
                        match values {
                            DescribedValues::Single(value) => {
                                let literal = if is_bool {
                                    ((*value != 0) != is_inverted).to_string()
                                } else {
                                    value.to_string()
                                };
                                writeln!(w, "{type_name}::{name} => {literal},")?;
                            }
                            DescribedValues::Several(_) => {
                                let value = match (is_bool, is_inverted) {
                                    (true, true) => "v == 0",
                                    (true, false) => "v != 0",
                                    (false, _) => "v",
                                };
                                writeln!(w, "{type_name}::{name}(v) => {value},")?;
                            }
                        }
                    }
                    let ret = if is_scaled { "return " } else { "" };
                    writeln!(w, "{type_name}::Other(x) => {ret}x,")?;
                }
                if is_scaled {
                    writeln!(w, "}};")?;
                    scale_raw_value(&mut w, signal)?;
                } else {
                    writeln!(w, "}}")?;
                }
            }
            writeln!(w, "}}")?;
        }
        writeln!(w, "}}")?;
        writeln!(w)?;
        Ok(())
    }
}

/// Limits the generated code if `SG_MUL_VAL_` has a large range of values.
const MAX_MULTIPLEXED_INDEXES: usize = 256;

/// The signals selected by each raw value of the multiplexor.
fn multiplexed_signals<'a>(
    dbc: &Dbc,
    msg: &'a Message,
    multiplexor: &Signal,
) -> Result<BTreeMap<u64, Vec<&'a Signal>>> {
    let mut result: BTreeMap<u64, Vec<&Signal>> = BTreeMap::new();
    for signal in &msg.signals {
        for index in multiplexed_indexes(dbc, msg, multiplexor, signal)? {
            result.entry(index).or_default().push(signal);
        }
    }
    Ok(result)
}

/// The raw values of the multiplexor that select the signal. Empty if the signal is not multiplexed.
fn multiplexed_indexes(
    dbc: &Dbc,
    msg: &Message,
    multiplexor: &Signal,
    signal: &Signal,
) -> Result<BTreeSet<u64>> {
    let MultiplexedSignal(index) = signal.multiplexer_indicator else {
        return Ok(BTreeSet::new());
    };
    let (low, high) = get_signal_raw_range(multiplexor).context("raw range")?;
    let is_possible = |index: &u64| (low..=high).contains(&i128::from(*index));

    // If `SG_MUL_VAL_` lists the signal, the index is only a hint for older tools
    let mut ranges = dbc
        .extended_multiplex
        .iter()
        .filter(|v| v.message_id == msg.id && v.signal_name == signal.name)
        .flat_map(|v| &v.mappings)
        .peekable();
    if ranges.peek().is_none() {
        ensure!(
            is_possible(&index),
            "multiplexor `{}` of message `{}` cannot have the value {index}",
            multiplexor.name,
            msg.name,
        );
        return Ok(BTreeSet::from([index]));
    }

    let mut indexes = BTreeSet::new();
    for range in ranges {
        ensure!(
            range.min_value <= range.max_value,
            "`SG_MUL_VAL_` lists the reversed range {}-{} for signal `{}`",
            range.min_value,
            range.max_value,
            signal.name,
        );
        indexes.extend(
            (range.min_value..=range.max_value)
                .take_while(is_possible)
                // One more than the limit is enough to detect that there are too many
                .take(MAX_MULTIPLEXED_INDEXES.saturating_add(1)),
        );
        ensure!(
            indexes.len() <= MAX_MULTIPLEXED_INDEXES,
            "signal `{}` is multiplexed by too many values, only {MAX_MULTIPLEXED_INDEXES} are supported",
            signal.name,
        );
    }
    ensure!(
        !indexes.is_empty(),
        "multiplexor `{}` of message `{}` cannot have any of the values that `SG_MUL_VAL_` lists for signal `{}`",
        multiplexor.name,
        msg.name,
        signal.name,
    );
    Ok(indexes)
}

/// Set an enum-backed signal. Value descriptions list raw values, so they must not be scaled or
/// checked against the DBC range, which often excludes special values like `Invalid`.
fn render_set_variant(
    w: &mut impl Write,
    signal: &Signal,
    msg: &Message,
    variants: &[ValDescription],
) -> Result<()> {
    let field = signal.field_name();
    let enum_type = enum_name(msg, signal);

    let variants = enum_variants(variants, signal);
    if variants.is_empty() {
        writeln!(w, "let {enum_type}::Other(v) = value;")?;
        writeln!(w, "self.set_{field}_phys_val(v)")?;
        return Ok(());
    }

    // Writing the payload only once keeps the generated code small
    writeln!(w, "let value = match value {{")?;
    {
        let mut w = PadAdapter::wrap(&mut *w);
        for variant in &variants {
            let name = &variant.name;
            match &variant.values {
                DescribedValues::Single(value) => writeln!(w, "{enum_type}::{name} => {value},")?,
                DescribedValues::Several(values) => {
                    let pattern = any_of_pattern(values);
                    writeln!(w, "{enum_type}::{name}(v @ {pattern}) => v,")?;
                    writeln!(
                        w,
                        "{enum_type}::{name}(_) => return Err({}),",
                        out_of_range_error(msg, signal),
                    )?;
                }
            }
        }
        writeln!(
            w,
            "{enum_type}::Other(v) => return self.set_{field}_phys_val(v),"
        )?;
    }
    writeln!(w, "}};")?;
    writeln!(w, "self.set_{field}_raw_val(value);")?;
    writeln!(w, "Ok(())")?;
    Ok(())
}

fn render_set_signal_multiplexer(
    w: &mut impl Write,
    multiplexor: &Signal,
    msg: &Message,
    switch_index: u64,
    signals: &[&Signal],
) -> Result<()> {
    writeln!(
        w,
        "/// Sets the raw value of `{}` to {switch_index}, and replaces all multiplexed signals with the",
        multiplexor.name,
    )?;
    writeln!(
        w,
        "/// contents of `value`, including the ones that were not set there. Other signals are only changed\n/// if they overlap with them."
    )?;
    writeln!(w, "#[inline(always)]")?;
    writeln!(
        w,
        "pub fn set_{enum_variant_wrapper}(&mut self, value: {enum_variant}) -> Result<(), CanError> {{",
        enum_variant_wrapper = multiplexed_enum_variant_wrapper_name(switch_index).to_snake_case(),
        enum_variant = multiplexed_enum_variant_name(msg, multiplexor, switch_index)?,
    )?;

    {
        let mut w = PadAdapter::wrap(w);

        bit_access::copy_stmts(&mut w, &multiplexed_bits(msg, signals)?)?;
        // The index is a raw value, so it must not be scaled or checked against the DBC range
        writeln!(
            w,
            "self.set_{}_raw_val({switch_index});",
            multiplexor.field_name()
        )?;
        writeln!(w, "Ok(())")?;
    }

    writeln!(w, "}}")?;
    writeln!(w)?;

    Ok(())
}

/// The payload bits to replace when selecting the given multiplexed signals.
/// They include the bits that only other multiplexed signals use, which resets them.
fn multiplexed_bits(msg: &Message, selected: &[&Signal]) -> Result<BTreeMap<u64, u8>> {
    let (always, multiplexed): (Vec<&Signal>, Vec<&Signal>) = msg
        .signals
        .iter()
        .partition(|v| matches!(v.multiplexer_indicator, Plain | Multiplexor));
    let mut mask = BTreeMap::new();
    // Bits of other multiplexed signals can overlap with signals that are always present
    for (signals, include) in [
        (multiplexed.as_slice(), true),
        (always.as_slice(), false),
        (selected, true),
    ] {
        for signal in signals {
            let (start, end) = start_end_bit(signal, msg)?;
            bit_access::update_mask(&mut mask, signal.byte_order, start, end, include)?;
        }
    }
    Ok(mask)
}

/// The signal's bit range within the message payload, validated to fit into the payload.
///
/// Little endian signals use `Lsb0` bit numbering, big endian signals use `Msb0` bit numbering.
fn start_end_bit(signal: &Signal, msg: &Message) -> Result<(u64, u64)> {
    match signal.byte_order {
        LittleEndian => le_start_end_bit(signal, msg),
        BigEndian => be_start_end_bit(signal, msg),
    }
}

fn be_start_end_bit(signal: &Signal, msg: &Message) -> Result<(u64, u64)> {
    let err = "calculating start bit";

    let x = signal.start_bit.checked_div(8).context(err)?;
    let x = x.checked_mul(8).context(err)?;

    let y = signal.start_bit.checked_rem(8).context(err)?;
    let y = 7u64.checked_sub(y).context(err)?;

    let start_bit = x.checked_add(y).context(err)?;
    let end_bit = start_bit
        .checked_add(signal.size)
        .context("calculating last bit position")?;

    let msg_bits = msg.size.checked_mul(8).context("message size overflow")?;

    ensure!(
        start_bit <= msg_bits,
        "signal starts at {start_bit}, but message is only {msg_bits} bits",
    );
    ensure!(
        end_bit <= msg_bits,
        "signal ends at {end_bit}, but message is only {msg_bits} bits",
    );
    Ok((start_bit, end_bit))
}

fn le_start_end_bit(signal: &Signal, msg: &Message) -> Result<(u64, u64)> {
    let msg_bits = msg.size.checked_mul(8).context("message size overflow")?;
    let start_bit = signal.start_bit;
    ensure!(
        start_bit <= msg_bits,
        "signal starts at {start_bit}, but message is only {msg_bits} bits",
    );

    let end_bit = signal
        .start_bit
        .checked_add(signal.size)
        .context("overflow calculating last bit position")?;
    ensure!(
        end_bit <= msg_bits,
        "signal ends at {end_bit}, but message is only {msg_bits} bits",
    );
    Ok((start_bit, end_bit))
}

/// The name of the getter, of the setter after `set_`, and of the parameter of `new()`.
///
/// Inverted bits have a `_phys_val` suffix, so that the name tells that the value is not the raw
/// bit. Enums don't need it, because their named variants stand for raw values. They have separate
/// `_phys_val` accessors for the number.
fn accessor_name(dbc: &Dbc, msg: &Message, signal: &Signal) -> String {
    let has_enum = dbc
        .value_descriptions_for_signal(msg.id, &signal.name)
        .is_some();
    accessor_name_for(signal, has_enum)
}

/// Same as [`accessor_name`], for a signal with a name that is not in the DBC file.
fn accessor_name_for(signal: &Signal, has_enum: bool) -> String {
    let field = signal.field_name();
    if is_inverted_bit(signal) && signal.multiplexer_indicator != Multiplexor && !has_enum {
        format!("{field}_phys_val")
    } else {
        field
    }
}

/// How the documentation of an accessor calls its value.
fn value_kind(accessor: &str, field: &str) -> &'static str {
    if accessor == field {
        "value"
    } else {
        "physical value"
    }
}

/// Public type of a signal as seen by `new()` and `set_*`. This is the
/// enum when the signal has one (and isn't the multiplexor selector), otherwise
/// it is the raw primitive type.
fn signal_pub_type(dbc: &Dbc, msg: &Message, signal: &Signal) -> String {
    if signal_variants(dbc, msg, signal).is_some() {
        enum_name(msg, signal)
    } else {
        physical_type(dbc, msg, signal).to_string()
    }
}

/// The type of a signal that contains the bits of an IEEE 754 float, as listed in `SIG_VALTYPE_`.
fn ieee_float_type(dbc: &Dbc, msg: &Message, signal: &Signal) -> Option<ValType> {
    match dbc.extended_value_type_for_signal(msg.id, &signal.name)? {
        SignalExtendedValueType::IEEEfloat32Bit => Some(ValType::F32),
        SignalExtendedValueType::IEEEdouble64bit => Some(ValType::F64),
        SignalExtendedValueType::SignedOrUnsignedInteger => None,
    }
}

/// Value descriptions list integers, so they do not apply to signals that contain floats.
fn remove_float_descriptions(dbc: &mut Dbc) {
    let floats: Vec<_> = dbc
        .signal_extended_value_type_list
        .iter()
        .filter(|v| {
            v.signal_extended_value_type != SignalExtendedValueType::SignedOrUnsignedInteger
        })
        .map(|v| (v.message_id, v.signal_name.clone()))
        .collect();
    dbc.value_descriptions.retain(|v| {
        !matches!(v, ValueDescription::Signal { message_id, name, .. }
            if floats.iter().any(|(id, float)| id == message_id && float == name))
    });
}

fn is_ieee_float(dbc: &Dbc, msg: &Message, signal: &Signal) -> bool {
    ieee_float_type(dbc, msg, signal).is_some()
}

/// The type of the physical value, ignoring value descriptions.
fn physical_type(dbc: &Dbc, msg: &Message, signal: &Signal) -> ValType {
    ieee_float_type(dbc, msg, signal).unwrap_or_else(|| ValType::from_signal(signal))
}

fn ieee_float_from_payload(
    w: &mut impl Write,
    signal: &Signal,
    msg: &Message,
    typ: ValType,
) -> Result<()> {
    let value = format!("{typ}::from_bits({})", read_fn(signal, msg, false)?);
    if is_unscaled(signal) {
        writeln!(w, "{value}")?;
    } else {
        writeln!(w, "let factor = {};", typ.float_literal(signal.factor))?;
        writeln!(w, "let offset = {};", typ.float_literal(signal.offset))?;
        writeln!(w, "{value} * factor + offset")?;
    }
    Ok(())
}

fn ieee_float_to_payload(
    w: &mut impl Write,
    signal: &Signal,
    msg: &Message,
    typ: ValType,
) -> Result<()> {
    if !is_unscaled(signal) {
        writeln!(w, "let factor = {};", typ.float_literal(signal.factor))?;
        writeln!(w, "let offset = {};", typ.float_literal(signal.offset))?;
        writeln!(w, "let raw = (value - offset) / factor;")?;
        // Infinity and NaN are valid, but scaling must not turn a finite value into them
        writeln!(w, "if value.is_finite() && !raw.is_finite() {{")?;
        writeln!(w, "    return Err({});", out_of_range_error(msg, signal))?;
        writeln!(w, "}}")?;
        writeln!(w, "let value = raw;")?;
    }
    writeln!(w, "let value = value.to_bits();")?;
    pack_unsigned_bits(w, signal, msg)?;
    writeln!(w, "Ok(())")?;
    Ok(())
}

/// Value descriptions of a signal that uses an enum in its public API.
fn signal_variants<'a>(
    dbc: &'a Dbc,
    msg: &Message,
    signal: &Signal,
) -> Option<&'a [ValDescription]> {
    if signal.multiplexer_indicator == Multiplexor {
        return None;
    }
    dbc.value_descriptions_for_signal(msg.id, &signal.name)
}

fn signal_from_payload(w: &mut impl Write, signal: &Signal, msg: &Message) -> Result<()> {
    let field = signal.field_name();
    if ValType::from_signal(signal) == ValType::Bool {
        let is_set = match (is_inverted_bit(signal), signal.value_type) {
            (true, _) => "== 0",
            // The only bit is the sign, so the raw value is -1
            (false, Signed) => "!= 0",
            (false, Unsigned) => "== 1",
        };
        writeln!(w, "self.{field}_raw_val() {is_set}")?;
        return Ok(());
    }
    if is_unscaled(signal) {
        writeln!(w, "self.{field}_raw_val()")?;
        return Ok(());
    }

    writeln!(
        w,
        r"let signal = {};",
        read_fn(signal, msg, signal.value_type == Signed)?
    )?;
    writeln!(w)?;
    scale_raw_value(w, signal)
}

/// Convert the raw value in the `signal` variable to the physical one.
fn scale_raw_value(w: &mut impl Write, signal: &Signal) -> Result<()> {
    let typ = ValType::from_signal(signal);
    match typ {
        ValType::F32 | ValType::F64 => {
            // Scaling is always done on floats
            writeln!(w, "let factor = {};", typ.float_literal(signal.factor))?;
            writeln!(w, "let offset = {};", typ.float_literal(signal.offset))?;
            writeln!(w, "(signal as {typ}) * factor + offset")?;
        }
        ValType::Bool | ValType::UnsignedInt(_) | ValType::SignedInt(_) => {
            let calc = get_scaling_type(signal).context("scaling type")?;
            let (factor, offset) = get_int_scaling(signal).context("integer scaling")?;
            writeln!(w, "let factor = {factor};")?;
            let raw_typ = ValType::from_signal_int(signal);
            let raw = if calc == raw_typ {
                "signal".to_string()
            } else if Some(calc) == raw_typ.unsigned_to_signed() {
                // There is no iNN::from(uNN), but all raw values fit
                "signal.cast_signed()".to_string()
            } else {
                format!("{calc}::from(signal)")
            };

            let op = if offset >= 0 { "add" } else { "sub" };
            let value = format!(
                "{raw}.saturating_mul(factor).saturating_{op}({})",
                offset.unsigned_abs(),
            );
            if calc == typ {
                writeln!(w, "{value}")?;
            } else {
                // All scaled values fit into the physical type
                writeln!(w, "({value}) as {typ}")?;
            }
        }
    }
    Ok(())
}

/// Expression reading the raw integer value of a signal.
fn read_fn(signal: &Signal, msg: &Message, signed: bool) -> Result<String> {
    let (start, end) = start_end_bit(signal, msg)?;
    let size = IntSize::from_size(signal.size);
    bit_access::read_expr(signal.byte_order, start, end, size, signed)
}

/// Expression creating the error for a value that the signal cannot have.
fn out_of_range_error(msg: &Message, signal: &Signal) -> String {
    format!(
        "CanError::ParameterOutOfRange {{ message_id: {}::MESSAGE_ID, signal: {:?} }}",
        msg.type_name(),
        signal.name,
    )
}

/// Keeps the raw limits finite, even if the factor is zero.
const MAX_EXTRA_BITS: f64 = 100.0;

/// Convert the physical `value` to the raw one, returning an error if it does not fit into the signal.
/// `range_checked` tells if `value` was already checked against the DBC minimum and maximum.
fn signal_to_payload(
    w: &mut impl Write,
    signal: &Signal,
    msg: &Message,
    range_checked: bool,
) -> Result<()> {
    let (low, high) =
        get_signal_raw_range(signal).context("only signals of 1 to 64 bits are supported")?;
    let typ = ValType::from_signal(signal);
    let raw_typ = ValType::from_signal_int(signal);
    let err = out_of_range_error(msg, signal);
    match typ {
        ValType::Bool => {
            // Map boolean to byte so we can pack it
            let not = if is_inverted_bit(signal) { "!" } else { "" };
            writeln!(w, "let value = {not}value as u8;")?;
        }
        ValType::F32 | ValType::F64 => {
            // Values less than 0.5 out of range still fit after rounding. If `f64` cannot represent
            // all raw values together with the offset, this needs a bigger margin.
            let float_bits = get_float_bits(signal).context("raw range")?;
            let margin = (float_bits - F64_EXACT_BITS)
                .clamp(-1.0, MAX_EXTRA_BITS)
                .exp2();
            let above = typ.float_literal(low as f64 - margin);
            let below = typ.float_literal(high as f64 + margin);
            writeln!(w, "let factor = {};", typ.float_literal(signal.factor))?;
            writeln!(w, "let offset = {};", typ.float_literal(signal.offset))?;
            writeln!(w, "let value = (value - offset) / factor;")?;
            // Negated to also reject NaN
            writeln!(w, "if !(value > {above} && value < {below}) {{")?;
            writeln!(w, "    return Err({err});")?;
            writeln!(w, "}}")?;
            // Round to the nearest raw value, because `round()` is not available in `no_std`.
            // The conversion drops the fraction, and clamps the value to the integer type.
            // Adding exactly 0.5 can round the sum up to the next integer, for values just below a half
            // and for large odd values. The largest float below 0.5 is still enough to round a half up.
            let half = if typ == ValType::F32 {
                "0.49999997_f32"
            } else {
                "0.49999999999999994_f64"
            };
            let half = if signal.value_type == Signed {
                format!("{half}.copysign(value)")
            } else {
                half.to_string()
            };
            writeln!(w, "let value = (value + {half}) as {raw_typ};")?;
            if !matches!(signal.size, 8 | 16 | 32 | 64) {
                writeln!(w, "let value = value.clamp({low}, {high});")?;
            }
            writeln!(w)?;
        }
        _ if is_unscaled(signal) => {
            // `value` is already the raw type, but it can have more bits than the signal.
            let (min, max) = get_int_limits(signal, typ).context("signal limits")?;
            let known_to_fit = range_checked && low <= min && max <= high;
            if !known_to_fit && !matches!(signal.size, 8 | 16 | 32 | 64) {
                writeln!(w, "if !({low}..={high}).contains(&value) {{")?;
                writeln!(w, "    return Err({err});")?;
                writeln!(w, "}}")?;
            }
        }
        _ => {
            let calc = get_scaling_type(signal).context("scaling type")?;
            let (factor, offset) = get_int_scaling(signal).context("integer scaling")?;
            if calc == typ {
                // No conversion is needed
            } else if Some(calc) == typ.unsigned_to_signed() {
                // Only `u128` to `i128`, because there is no wider type
                writeln!(
                    w,
                    "let value = {calc}::try_from(value).map_err(|_| {err})?;"
                )?;
            } else {
                writeln!(w, "let value = {calc}::from(value);")?;
            }
            writeln!(w, "let factor = {factor};")?;
            let op = if offset >= 0 { "sub" } else { "add" };
            writeln!(
                w,
                "let value = value.checked_{op}({})",
                offset.unsigned_abs()
            )?;
            if factor.unsigned_abs() <= 1 {
                // Dividing the minimum value by -1 overflows
                writeln!(w, "    .and_then(|v| v.checked_div(factor))")?;
            } else {
                // Round to the nearest raw value, and halves away from zero, like for floats
                let half = factor.unsigned_abs().div_ceil(2);
                let is_signed = matches!(calc, ValType::SignedInt(_));
                let (abs, sign) = if is_signed {
                    (".unsigned_abs()", " * v.signum()")
                } else {
                    ("", "")
                };
                let op = if factor < 0 { "-" } else { "+" };
                writeln!(w, "    .map(|v| {{")?;
                writeln!(w, "        let round = (v % factor){abs} >= {half};")?;
                writeln!(w, "        v / factor {op} {calc}::from(round){sign}")?;
                writeln!(w, "    }})")?;
            }
            writeln!(w, "    .filter(|v| ({low}..={high}).contains(v))")?;
            writeln!(w, "    .ok_or({err})?;")?;
            if calc != raw_typ {
                writeln!(w, "let value = value as {raw_typ};")?;
            }
            writeln!(w)?;
        }
    }

    pack_bits(w, signal, msg)?;

    writeln!(w, "Ok(())")?;
    Ok(())
}

/// Pack `value` into the message payload.
fn pack_bits(w: &mut impl Write, signal: &Signal, msg: &Message) -> Result<()> {
    if signal.value_type == Signed {
        let typ = ValType::from_signal_uint(signal);
        writeln!(w, "let value = {typ}::from_ne_bytes(value.to_ne_bytes());")?;
    }
    pack_unsigned_bits(w, signal, msg)
}

/// Pack `value`, which already has an unsigned type, into the message payload.
fn pack_unsigned_bits(w: &mut impl Write, signal: &Signal, msg: &Message) -> Result<()> {
    let (start, end) = start_end_bit(signal, msg)?;
    let size = IntSize::from_size(signal.size);
    bit_access::write_stmts(w, signal.byte_order, start, end, size)
}

/// Generate the raw getter and setter for a signal.
fn render_raw_accessors(w: &mut impl Write, signal: &Signal, msg: &Message) -> Result<()> {
    let field = signal.field_name();
    let typ = ValType::from_signal_int(signal);

    writeln!(w, "/// Returns the raw value of `{}`.", signal.name)?;
    writeln!(w, "///")?;
    writeln!(w, "/// - Start bit: {}", signal.start_bit)?;
    writeln!(w, "/// - Signal size: {} bits", signal.size)?;
    writeln!(w, "/// - Byte order: {:?}", signal.byte_order)?;
    writeln!(w, "/// - Value type: {:?}", signal.value_type)?;
    writeln!(w, "#[inline(always)]")?;
    writeln!(w, "pub fn {field}_raw_val(&self) -> {typ} {{")?;
    {
        let mut w = PadAdapter::wrap(&mut *w);
        writeln!(w, "{}", read_fn(signal, msg, signal.value_type == Signed)?)?;
    }
    writeln!(w, "}}")?;
    writeln!(w)?;

    // To avoid accidentally changing the multiplexor value without changing
    // the signals accordingly this fn is kept private for multiplexors.
    let visibility = if signal.multiplexer_indicator == Multiplexor {
        ""
    } else {
        "pub "
    };

    writeln!(w, "/// Sets the raw value of `{}`.", signal.name)?;
    if visibility.is_empty() {
        // Only used if the message has multiplexed signals.
        writeln!(w, "#[allow(dead_code)]")?;
    }
    writeln!(w, "#[inline(always)]")?;
    writeln!(
        w,
        "{visibility}fn set_{field}_raw_val(&mut self, value: {typ}) {{",
    )?;
    {
        let mut w = PadAdapter::wrap(&mut *w);
        pack_bits(&mut w, signal, msg)?;
    }
    writeln!(w, "}}")?;
    writeln!(w)?;

    Ok(())
}

/// Enum variant with the raw values that have its description.
struct EnumVariant<'a> {
    name: String,
    description: &'a str,
    /// The name has a number, because another description results in the same name.
    is_renamed: bool,
    values: DescribedValues,
}

enum DescribedValues {
    /// Generated as a unit variant, e.g. `Off`
    Single(i128),
    /// Generated as a variant that holds the raw value, e.g. `Reserved(u8)`
    Several(BTreeSet<i128>),
}

impl DescribedValues {
    fn insert(&mut self, value: i128) {
        match self {
            Self::Single(first) => *self = Self::Several(BTreeSet::from([*first, value])),
            Self::Several(values) => {
                values.insert(value);
            }
        }
    }
}

/// Pattern for any of the values, usable after `v @`.
fn any_of_pattern(values: &BTreeSet<i128>) -> String {
    if let (Some(&min), Some(&max)) = (values.first(), values.last())
        && values.len() > 2
        && values.iter().copied().eq(min..=max)
    {
        return format!("{min}..={max}");
    }
    let values: Vec<_> = values.iter().map(ToString::to_string).collect();
    format!("({})", values.join(" | "))
}

/// Group the described values by their description, ignoring differences in case, spaces and
/// underscores that do not matter for the name of the variant.
/// Skips values that the signal cannot have, and all but the first description of the same value.
fn enum_variants<'a>(descriptions: &'a [ValDescription], signal: &Signal) -> Vec<EnumVariant<'a>> {
    let mut seen_values = BTreeSet::new();
    let mut indexes: HashMap<_, usize> = HashMap::new();
    let mut variants: Vec<EnumVariant> = Vec::new();
    for description in descriptions {
        let Some(value) = get_described_raw_value(signal, description.id) else {
            continue;
        };
        if !seen_values.insert(value) {
            continue;
        }
        let description = description.description.as_str();
        let name = value_variant_name(description);
        let words = description
            .replace(|c: char| c.is_whitespace() || c == '_', "")
            .to_lowercase();
        match indexes.entry((name.clone(), words)) {
            Entry::Occupied(index) => variants[*index.get()].values.insert(value),
            Entry::Vacant(entry) => {
                entry.insert(variants.len());
                variants.push(EnumVariant {
                    name,
                    description,
                    is_renamed: false,
                    values: DescribedValues::Single(value),
                });
            }
        }
    }

    // Rust names have no symbols, so e.g. `Mode` and `Mode*` need a number. It must not result in
    // the name of another variant.
    let mut used: HashSet<String> = variants.iter().map(|v| v.name.clone()).collect();
    let mut numbers = HashMap::new();
    for variant in &mut variants {
        let numbers = match numbers.entry(variant.name.clone()) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => {
                // The first variant with this name keeps it
                entry.insert(2_u64..);
                continue;
            }
        };
        let name = numbers
            .map(|v| value_variant_name(&format!("{}_{v}", variant.description)))
            .find(|v| used.insert(v.clone()));
        if let Some(name) = name {
            variant.name = name;
            variant.is_renamed = true;
        }
    }
    variants
}

impl Config<'_> {
    fn render_embedded_can_frame(&self, w: &mut impl Write, msg: &Message) -> Result<()> {
        self.impl_embedded_can_frame.fmt_cfg(w, |w| {
            writeln!(
                w,
                "\
impl embedded_can::Frame for {0} {{
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {{
        if id.into() != Self::MESSAGE_ID {{
            None
        }} else {{
            data.try_into().ok()
        }}
    }}

    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {{
        None
    }}

    fn is_extended(&self) -> bool {{
        match Self::MESSAGE_ID {{
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }}
    }}

    fn is_remote_frame(&self) -> bool {{
        false
    }}

    fn id(&self) -> Id {{
        Self::MESSAGE_ID
    }}

    fn dlc(&self) -> usize {{
        self.raw.len()
    }}

    fn data(&self) -> &[u8] {{
        &self.raw
    }}
}}",
                msg.type_name(),
            )
        })
    }
}

/// Add the comment of a DBC file to the documentation.
fn render_comment(w: &mut impl Write, comment: &str) -> Result<()> {
    writeln!(w, "///")?;
    // Unlike `lines()`, Rust does not allow a single `\r` in documentation
    for line in comment.trim().lines().flat_map(|v| v.split('\r')) {
        writeln!(w, "/// {line}")?;
    }
    Ok(())
}

fn render_debug_impl(w: &mut impl Write, dbc: &Dbc, msg: &Message) -> Result<()> {
    let typ = msg.type_name();
    writeln!(w, r"impl core::fmt::Debug for {typ} {{")?;
    {
        let mut w = PadAdapter::wrap(w);
        writeln!(
            w,
            "fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {{",
        )?;
        {
            let mut w = PadAdapter::wrap(&mut w);
            writeln!(w, r"if f.alternate() {{")?;
            {
                let mut w = PadAdapter::wrap(&mut w);
                writeln!(w, r#"f.debug_struct("{typ}")"#)?;
                {
                    let mut w = PadAdapter::wrap(&mut w);
                    for signal in &msg.signals {
                        if signal.multiplexer_indicator == Plain {
                            let field = signal.field_name();
                            let accessor = accessor_name(dbc, msg, signal);
                            writeln!(w, r#".field("{field}", &self.{accessor}())"#)?;
                        }
                    }
                }
                writeln!(w, r".finish()")?;
            }
            writeln!(w, r"}} else {{")?;
            {
                let mut w = PadAdapter::wrap(&mut w);
                writeln!(w, r#"f.debug_tuple("{typ}").field(&self.raw).finish()"#)?;
            }
            writeln!(w, "}}")?;
        }
        writeln!(w, "}}")?;
    }
    writeln!(w, "}}")?;
    writeln!(w)?;
    Ok(())
}

fn render_defmt_impl(w: &mut impl Write, dbc: &Dbc, msg: &Message) -> Result<()> {
    let typ = msg.type_name();
    writeln!(w, r"impl defmt::Format for {typ} {{")?;
    {
        let mut w = PadAdapter::wrap(w);
        writeln!(w, "fn format(&self, f: defmt::Formatter) {{")?;
        {
            let mut w = PadAdapter::wrap(&mut w);
            writeln!(w, r"defmt::write!(f,")?;
            {
                let mut w = PadAdapter::wrap(&mut w);
                write!(w, r#""{typ} {{{{"#)?;
                {
                    for signal in &msg.signals {
                        if signal.multiplexer_indicator == Plain {
                            write!(w, r" {}={{:?}}", signal.name)?;
                        }
                    }
                }
                writeln!(w, r#" }}}}","#)?;

                for signal in &msg.signals {
                    if signal.multiplexer_indicator == Plain {
                        writeln!(w, "self.{}(),", accessor_name(dbc, msg, signal))?;
                    }
                }
                writeln!(w, r");")?;
            }
            writeln!(w, "}}")?;
        }
    }
    writeln!(w, "}}")?;
    writeln!(w)?;
    Ok(())
}

impl Config<'_> {
    fn render_multiplexor_enums(
        &self,
        w: &mut impl Write,
        dbc: &Dbc,
        msg: &Message,
        multiplexor_signal: &Signal,
    ) -> Result<()> {
        ensure!(
            multiplexor_signal.multiplexer_indicator == Multiplexor,
            "signal {} is not the multiplexor",
            multiplexor_signal.name,
        );

        let multiplexed_signals = multiplexed_signals(dbc, msg, multiplexor_signal)?;

        writeln!(w, "/// Defined values for multiplexed signal {}", msg.name)?;
        self.write_allow_dead_code(w)?;

        writeln!(w, "#[derive(Clone, Copy)]")?;
        self.impl_debug.fmt_attr(w, "derive(Debug)")?;
        self.impl_defmt.fmt_attr(w, "derive(defmt::Format)")?;
        self.impl_serde.fmt_attr(w, "derive(Serialize)")?;
        self.impl_serde.fmt_attr(w, "derive(Deserialize)")?;

        let enum_name = multiplex_enum_name(msg, multiplexor_signal)?;
        writeln!(w, "pub enum {enum_name} {{")?;

        {
            let mut w = PadAdapter::wrap(w);
            for switch_index in multiplexed_signals.keys() {
                writeln!(
                    w,
                    "{multiplexed_wrapper_name}({multiplexed_name}),",
                    multiplexed_wrapper_name = multiplexed_enum_variant_wrapper_name(*switch_index),
                    multiplexed_name =
                        multiplexed_enum_variant_name(msg, multiplexor_signal, *switch_index)?,
                )?;
            }
        }
        writeln!(w, "}}")?;
        writeln!(w)?;

        for (switch_index, multiplexed_signals) in &multiplexed_signals {
            let struct_name =
                multiplexed_enum_variant_name(msg, multiplexor_signal, *switch_index)?;

            self.write_allow_dead_code(w)?;
            self.impl_debug.fmt_attr(w, "derive(Debug)")?;
            self.impl_defmt.fmt_attr(w, "derive(defmt::Format)")?;
            self.impl_serde.fmt_attr(w, "derive(Serialize)")?;
            self.impl_serde.fmt_attr(w, "derive(Deserialize)")?;
            writeln!(w, "#[derive(Clone, Copy)]")?;
            writeln!(w, "pub struct {struct_name} {{")?;
            // Arrays of more than 32 bytes don't implement the `serde` traits
            self.impl_serde
                .fmt_attr(&mut *w, "serde(with = \"serde_bytes\")")?;
            writeln!(w, "raw: [u8; {}],", msg.size)?;
            writeln!(w, "}}")?;
            writeln!(w)?;

            writeln!(w, "impl Default for {struct_name} {{")?;
            writeln!(w, "    fn default() -> Self {{ Self::new() }}")?;
            writeln!(w, "}}")?;
            writeln!(w)?;

            self.write_allow_dead_code(w)?;
            writeln!(w, "impl {struct_name} {{")?;

            writeln!(
                w,
                "pub fn new() -> Self {{ Self {{ raw: [{}; {}] }} }}",
                self.padding_byte(),
                msg.size
            )?;

            for signal in multiplexed_signals {
                self.render_signal(w, signal, dbc, msg)?;
            }

            writeln!(w, "}}")?;
            writeln!(w)?;
        }

        Ok(())
    }

    fn render_arbitrary(&self, w: &mut impl Write, dbc: &Dbc, msg: &Message) -> Result<()> {
        self.write_allow_dead_code(w)?;
        let typ = msg.type_name();
        writeln!(w, "impl<'a> Arbitrary<'a> for {typ} {{")?;
        {
            let filtered_signals: Vec<&Signal> = arbitrary_signals(msg).collect();
            let mut w = PadAdapter::wrap(w);
            writeln!(
                w,
                "fn arbitrary({}u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {{",
                if filtered_signals.is_empty() { "_" } else { "" },
            )?;
            {
                let mut w = PadAdapter::wrap(&mut w);

                // Not assigned to variables, because a signal can have the same name as `u`
                let args = filtered_signals
                    .iter()
                    .map(|signal| {
                        let value = signal_to_arbitrary(dbc, msg, signal)?;
                        let is_enum_backed = signal_pub_type(dbc, msg, signal)
                            != physical_type(dbc, msg, signal).to_string();
                        Ok(if is_enum_backed {
                            format!("{}::Other({value})", enum_name(msg, signal))
                        } else {
                            value
                        })
                    })
                    .collect::<Result<Vec<_>>>()?;

                writeln!(
                    w,
                    "{typ}::new({args}).map_err(|_| arbitrary::Error::IncorrectFormat)",
                    typ = msg.type_name(),
                    args = args.join(","),
                )?;
            }
            writeln!(w, "}}")?;
        }
        writeln!(w, "}}")?;

        Ok(())
    }

    fn render_error(&self, w: &mut impl Write) -> Result<()> {
        w.write_all(
            r#"
        #[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanError {
    UnknownMessageId(embedded_can::Id),
    /// Signal parameter is not within the range
    /// defined in the dbc
    ParameterOutOfRange {
        /// dbc message id
        message_id: embedded_can::Id,
        /// dbc signal name, with a number if it was renamed to avoid a name clash
        signal: &'static str,
    },
    InvalidPayloadSize,
    /// Multiplexor value not defined in the dbc
    InvalidMultiplexor {
        /// dbc message id
        message_id: embedded_can::Id,
        /// Multiplexor value not defined in the dbc
        multiplexor: i64,
    },
}

impl core::fmt::Display for CanError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self:?}")
    }
}
        "#
            .as_bytes(),
        )?;

        // `embedded_can::Id` does not implement `defmt::Format`, so it cannot be derived
        self.impl_defmt.fmt_cfg(&mut *w, |w| {
            w.write_all(
                br#"impl defmt::Format for CanError {
    fn format(&self, f: defmt::Formatter) {
        struct FormatId<'a>(&'a Id);

        impl defmt::Format for FormatId<'_> {
            fn format(&self, f: defmt::Formatter) {
                match self.0 {
                    Id::Standard(id) => { defmt::write!(f, "Standard({=u16:#x})", id.as_raw()); }
                    Id::Extended(id) => { defmt::write!(f, "Extended({=u32:#x})", id.as_raw()); }
                }
            }
        }

        match self {
            Self::UnknownMessageId(id) => { defmt::write!(f, "UnknownMessageId({})", FormatId(id)); }
            Self::ParameterOutOfRange { message_id, signal } => {
                defmt::write!(
                    f,
                    "ParameterOutOfRange {{ message_id: {}, signal: {=str} }}",
                    FormatId(message_id),
                    signal
                );
            }
            Self::InvalidPayloadSize => { defmt::write!(f, "InvalidPayloadSize"); }
            Self::InvalidMultiplexor { message_id, multiplexor } => {
                defmt::write!(
                    f,
                    "InvalidMultiplexor {{ message_id: {}, multiplexor: {=i64} }}",
                    FormatId(message_id),
                    multiplexor
                );
            }
        }
    }
}
"#,
            )
        })?;

        self.impl_error.fmt_cfg(w, |w| {
            writeln!(w, "impl core::error::Error for CanError {{}}")
        })
    }

    fn render_arbitrary_helpers(&self, w: &mut impl Write, dbc: &Dbc) -> Result<()> {
        let is_used = |typ| {
            dbc.messages
                .iter()
                .flat_map(|msg| arbitrary_signals(msg).map(move |signal| (msg, signal)))
                .filter(|(msg, signal)| has_limits(signal) || !is_ieee_float(dbc, msg, signal))
                .any(|(msg, signal)| physical_type(dbc, msg, signal) == typ)
        };
        let types = [
            (ValType::F32, "random_int as f32", "steps as f32"),
            (ValType::F64, "f64::from(random_int)", "f64::from(steps)"),
        ];
        let types: Vec<_> = types.into_iter().filter(|v| is_used(v.0)).collect();
        if types.is_empty() {
            return Ok(());
        }

        self.impl_arbitrary.fmt_cfg(&mut *w, |w| {
            self.write_allow_dead_code(w)?;
            writeln!(w, "trait UnstructuredFloatExt<T> {{")?;
            writeln!(w, "    fn float_in_range(&mut self, range: core::ops::RangeInclusive<T>) -> arbitrary::Result<T>;")?;
            writeln!(w, "}}")?;
            writeln!(w)?;
            Ok::<_, Error>(())
        })?;

        for (typ, random_int, steps) in types {
            self.impl_arbitrary.fmt_cfg(&mut *w, |w| {
                writeln!(w, "impl UnstructuredFloatExt<{typ}> for arbitrary::Unstructured<'_> {{")?;
                writeln!(w, "    fn float_in_range(&mut self, range: core::ops::RangeInclusive<{typ}>) -> arbitrary::Result<{typ}> {{")?;
                writeln!(w, "        let min = range.start();")?;
                writeln!(w, "        let max = range.end();")?;
                writeln!(w, "        let steps = u32::MAX;")?;
                writeln!(w, "        let random_int: u32 = self.int_in_range(0..=steps)?;")?;
                writeln!(w, "        let ratio = ({random_int}) / ({steps});")?;
                // `max - min` could overflow, and the result could be rounded to be out of range
                writeln!(w, "        let random = min * (1.0 - ratio) + max * ratio;")?;
                writeln!(w, "        Ok(random.clamp(*min, *max))")?;
                writeln!(w, "    }}")?;
                writeln!(w, "}}")?;
                writeln!(w)?;
                Ok::<_, Error>(())
            })?;
        }
        Ok(())
    }
}

/// The signals that `Arbitrary` implementations generate values for.
fn arbitrary_signals(msg: &Message) -> impl Iterator<Item = &Signal> {
    msg.signals
        .iter()
        .filter(|v| matches!(v.multiplexer_indicator, Plain | Multiplexor))
}

fn signal_to_arbitrary(dbc: &Dbc, msg: &Message, signal: &Signal) -> Result<String> {
    let typ = physical_type(dbc, msg, signal);
    if typ == ValType::Bool {
        return Ok("u.int_in_range(0..=1)? == 1".to_string());
    }
    let (min, max) = if !is_ieee_float(dbc, msg, signal) {
        get_settable_limits(signal)
    } else if has_limits(signal) {
        get_signal_limits(signal, typ)
    } else {
        return Ok(format!("u.arbitrary::<{typ}>()?"));
    }
    .context("signal limits")?;
    Ok(if matches!(typ, ValType::F32 | ValType::F64) {
        format!("u.float_in_range({min}_{typ}..={max}_{typ})?")
    } else {
        format!("u.int_in_range({min}..={max})?")
    })
}

/// Fail if several messages have the same ID, because only the first one could ever be received.
fn check_unique_ids(dbc: &Dbc) -> Result<()> {
    let mut names = HashMap::new();
    for msg in &dbc.messages {
        if let Some(first) = names.insert(msg.id, &msg.name) {
            bail!(
                "messages `{first}` and `{}` have the same ID {:#x}",
                msg.name,
                msg.id.raw(),
            );
        }
    }
    Ok(())
}

/// Fail if the message has several multiplexors, or multiplexed signals without one, because the
/// generated code would miss some signals.
fn check_multiplexing(dbc: &Dbc, msg: &Message) -> Result<()> {
    let is_main = |s: &&Signal| s.multiplexer_indicator == Multiplexor;
    let multiplexor = msg.signals.iter().find(is_main).map(|s| &s.name);
    let additional = msg.signals.iter().filter(is_main).nth(1).or_else(|| {
        msg.signals
            .iter()
            .find(|s| matches!(s.multiplexer_indicator, MultiplexorAndMultiplexedSignal(_)))
    });
    if let Some(additional) = additional {
        bail!(
            "extended multiplexing is not supported: signal `{}` is an additional multiplexor",
            additional.name,
        );
    }
    if multiplexor.is_none()
        && let Some(signal) = msg
            .signals
            .iter()
            .find(|s| matches!(s.multiplexer_indicator, MultiplexedSignal(_)))
    {
        bail!(
            "signal `{}` is multiplexed, but the message has no multiplexor",
            signal.name,
        );
    }
    for mux in dbc
        .extended_multiplex
        .iter()
        .filter(|v| v.message_id == msg.id && msg.signals.iter().any(|s| s.name == v.signal_name))
    {
        ensure!(
            Some(&mux.multiplexor_signal_name) == multiplexor,
            "signal `{}` is multiplexed by `{}`, which is not the multiplexor of the message",
            mux.signal_name,
            mux.multiplexor_signal_name,
        );
    }
    Ok(())
}

/// Resolve a [`FieldSource`] to a Rust literal.
fn resolve_field_source(source: &FieldSource<'_>, target: &AttrTarget<'_>) -> Option<String> {
    let AttrTarget {
        msg,
        dbc,
        signal,
        node,
    } = *target;
    match source {
        FieldSource::Attr(name) => match (signal, node) {
            (Some(s), None) => dbc.resolved_signal_attribute(msg.id, &s.name, name),
            (None, None) => dbc.resolved_message_attribute(msg.id, name),
            (Some(s), Some(n)) => {
                resolved_node_relation_attribute(dbc, n, msg.id, Some(&s.name), name)
            }
            (None, Some(n)) => resolved_node_relation_attribute(dbc, n, msg.id, None, name),
        }
        .map(attr_value_literal),
        FieldSource::MessageAttr(name) => dbc
            .resolved_message_attribute(msg.id, name)
            .map(attr_value_literal),
        FieldSource::StartBit => signal.map(|s| s.start_bit.to_string()),
        FieldSource::StartByte => signal.map(|s| signal_start_byte(s).to_string()),
        FieldSource::BitWidth => signal.map(|s| s.size.to_string()),
        FieldSource::MessageSize => Some(msg.size.to_string()),
        FieldSource::Int(v) => Some(v.to_string()),
        FieldSource::Str(v) => Some(format!("{v:?}")),
        FieldSource::NodeName => node.map(|n| format!("{n:?}")),
    }
}

/// Lookup an assigned node relation attribute value. This can be either
/// node-to-signal (`BA_REL_ ... BU_SG_REL_`, `signal_name: Some`) or
/// node-to-message (`BA_REL_ ... BU_BO_REL_`, `signal_name: None`).
fn node_relation_attribute<'a>(
    dbc: &'a Dbc,
    node_name: &str,
    message_id: MessageId,
    signal_name: Option<&str>,
    name: &str,
) -> Option<&'a AttributeValue> {
    dbc.relation_attribute_values.iter().find_map(|rel| {
        if rel.name != name {
            return None;
        }
        match (&rel.details, signal_name) {
            (
                AttributeValueForRelationType::NodeToSignal {
                    node_name: n,
                    message_id: mid,
                    signal_name: sig,
                    value,
                },
                Some(want_sig),
            ) if n == node_name && *mid == message_id && sig == want_sig => Some(value),
            (
                AttributeValueForRelationType::NodeToMessage {
                    node_name: n,
                    message_id: mid,
                    value,
                },
                None,
            ) if n == node_name && *mid == message_id => Some(value),
            _ => None,
        }
    })
}

/// Lookup a node relation attribute value.
/// Uses the default (`BA_DEF_DEF_REL_`) if a value is not assigned.
fn resolved_node_relation_attribute<'a>(
    dbc: &'a Dbc,
    node_name: &str,
    message_id: MessageId,
    signal_name: Option<&str>,
    name: &str,
) -> Option<&'a AttributeValue> {
    node_relation_attribute(dbc, node_name, message_id, signal_name, name).or_else(|| {
        dbc.relation_attribute_defaults
            .iter()
            .find(|d| d.name == name)
            .map(|d| &d.value)
    })
}

/// Byte index of a signal's start bit.
fn signal_start_byte(signal: &Signal) -> u64 {
    signal.start_bit.checked_div(8).unwrap_or(0)
}

/// Render an attribute value as an un-suffixed Rust literal.
fn attr_value_literal(value: &AttributeValue) -> String {
    match value {
        AttributeValue::Uint(v) => v.to_string(),
        AttributeValue::Int(v) => v.to_string(),
        AttributeValue::Double(v) => format!("{v:?}"),
        AttributeValue::String(v) => format!("{v:?}"),
    }
}

/// Cycle time in milliseconds from the `GenMsgCycleTime` attribute (`BA_`) or its default value
/// (`BA_DEF_DEF_`), if it is a non-negative integer that fits within a `u32`.
fn message_cycle_time_ms(dbc: &Dbc, id: MessageId) -> Option<u32> {
    let to_ms = |value: &AttributeValue| match value {
        AttributeValue::Uint(v) => u32::try_from(*v).ok(),
        AttributeValue::Int(v) => u32::try_from(*v).ok(),
        AttributeValue::Double(_) | AttributeValue::String(_) => None,
    };
    let name = "GenMsgCycleTime";
    match dbc.message_attribute(id, name) {
        Some(value) => to_ms(value),
        // Most files have a default of 0, which means that messages are not cyclic
        None => dbc
            .attribute_default(name)
            .and_then(to_ms)
            .filter(|v| *v > 0),
    }
}

impl Config<'_> {
    /// Generate Rust structs matching DBC input description and return as String
    pub fn generate(self) -> Result<String> {
        let mut out = Vec::new();
        self.codegen(&mut out)
            .context("could not generate Rust code")?;
        // Parse and re-format the generated code to allow for future
        // syn/quote codegen migration. Note that this is inefficient at the moment,
        // but this shouldn't be significantly noticeable.
        let out = std::str::from_utf8(&out).context("Failed to convert output to str")?;
        let file = syn::parse_file(out).context("Failed to parse generated Rust code")?;
        Ok(prettyplease::unparse(&file))
    }

    /// Generate Rust structs matching DBC input description and write to `out`
    pub fn write(self, mut out: impl Write) -> Result<()> {
        out.write_all(self.generate()?.as_bytes())?;
        Ok(())
    }

    /// Generate Rust structs matching DBC input description and write to file at `path`
    pub fn write_to_file<P: AsRef<Path>>(self, path: P) -> Result<()> {
        let path = path.as_ref();
        // Generate everything first to keep the existing file in case of an error
        let code = self.generate()?;
        fs::write(path, code).with_context(|| format!("could not write `{}`", path.display()))
    }

    /// Initial value of all payload bytes in new messages.
    fn padding_byte(&self) -> &'static str {
        if self.padding_bit_value {
            "0xFF"
        } else {
            "0x00"
        }
    }

    fn write_allow_dead_code(&self, w: &mut impl Write) -> Result<()> {
        if self.allow_dead_code {
            writeln!(w, "{ALLOW_DEADCODE}")?;
        }
        Ok(())
    }
}
