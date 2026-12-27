//! Different DBC names can result in the same Rust name, e.g. `Foo_Bar` and `FOO_BAR`. This module
//! finds all such clashes in one place, before any code is generated.
//!
//! Only the names that would not compile are changed, by adding a number to the DBC name.

use std::collections::{BTreeSet, HashSet};

use can_dbc::MultiplexIndicator::{
    MultiplexedSignal, Multiplexor, MultiplexorAndMultiplexedSignal, Plain,
};
use can_dbc::{AttributeValueForRelationType, Comment, Dbc, Message, Signal, ValueDescription};
use heck::ToSnakeCase as _;

use crate::signal_type::ValType;
use crate::utils::{
    MessageExt, SignalExt, enum_name, multiplex_enum_name, multiplexed_enum_variant_name,
    multiplexed_enum_variant_wrapper_name,
};
use crate::{accessor_name_for, message_ignored, multiplexed_indexes, multiplexed_signals};

/// Types that the generated code defines, imports, or uses from the prelude.
const RESERVED_TYPES: &[&str] = &[
    "Arbitrary",
    "CanError",
    "Default",
    "Deserialize",
    "ExtendedId",
    "From",
    "Id",
    "Into",
    "Messages",
    "Option",
    "Result",
    "Serialize",
    "StandardId",
    "Unstructured",
    "UnstructuredFloatExt",
];

/// Where a generated name must be unique.
#[derive(PartialEq, Eq, Hash)]
enum Scope {
    /// Types in the generated module
    Types,
    /// Constants of the message with this index
    Consts(usize),
    /// Methods of the message with this index, or of one of its multiplexed types
    Methods(usize, Option<u64>),
}

type Names = HashSet<(Scope, String)>;

/// Rename messages and signals whose generated Rust names clash with each other or with names that
/// the generated code needs.
pub fn make_names_unique(dbc: &mut Dbc) {
    let mut used: Names = RESERVED_TYPES
        .iter()
        .map(|v| (Scope::Types, (*v).to_string()))
        .collect();

    // New names must not take the names of other messages
    let originals: HashSet<String> = dbc.messages.iter().map(MessageExt::type_name).collect();

    // The types of all messages take precedence over the types of signals
    for index in 0..dbc.messages.len() {
        if message_ignored(&dbc.messages[index]) {
            continue;
        }
        let msg = &mut dbc.messages[index];
        let original = msg.name.clone();
        for name in candidates(&original) {
            msg.name = name;
            let type_name = msg.type_name();
            if (msg.name == original || !originals.contains(&type_name))
                && used.insert((Scope::Types, type_name))
            {
                break;
            }
        }
        if msg.name != original {
            describe_renamed_message(dbc, index, &original);
        }
    }

    for index in 0..dbc.messages.len() {
        if !message_ignored(&dbc.messages[index]) {
            rename_signals(dbc, index, &mut used);
        }
    }
}

fn rename_signals(dbc: &mut Dbc, msg_index: usize, used: &mut Names) {
    let msg = dbc.messages[msg_index].clone();
    // Nothing is generated for multiplexed signals without a multiplexor. Errors are reported when
    // generating the code.
    let multiplexor = msg
        .signals
        .iter()
        .find(|v| v.multiplexer_indicator == Multiplexor);
    let indexes: BTreeSet<u64> = multiplexor
        .and_then(|v| multiplexed_signals(dbc, &msg, v).ok())
        .map(|v| v.into_keys().collect())
        .unwrap_or_default();
    // New names must not take the names of other signals
    let originals: HashSet<String> = msg.signals.iter().map(SignalExt::field_name).collect();

    // `from_can_message` calls `try_from` of the trait
    for name in ["new", "raw", "try_from"] {
        used.insert((Scope::Methods(msg_index, None), name.to_string()));
    }
    for &index in &indexes {
        let setter = format!("set_{}", wrapper_method(index));
        used.insert((Scope::Methods(msg_index, None), setter));
        used.insert((Scope::Methods(msg_index, Some(index)), "new".to_string()));
    }

    for (signal_index, original) in msg.signals.iter().enumerate() {
        // If the DBC file repeats a name, all references belong to the first signal. The others use
        // the same enum, unless they get a new name.
        let is_first = msg.signals[..signal_index]
            .iter()
            .all(|v| v.name != original.name);
        let has_descriptions = dbc
            .value_descriptions_for_signal(msg.id, &original.name)
            .is_some();
        let mut signal = original.clone();
        for name in candidates(&original.name) {
            signal.name = name;
            if signal.name != original.name && originals.contains(&signal.field_name()) {
                continue;
            }
            let has_enum = has_descriptions && (is_first || signal.name == original.name);
            let signal_indexes = multiplexor
                // `SG_MUL_VAL_` still has the original name
                .map(|v| {
                    multiplexed_indexes(dbc, &msg, v, if is_first { original } else { &signal })
                })
                .and_then(Result::ok)
                .unwrap_or_default();
            let mut names = signal_names(
                msg_index,
                &msg,
                &signal,
                has_enum,
                &indexes,
                &signal_indexes,
            );
            if has_enum && is_first {
                names.push((Scope::Types, enum_name(&msg, &signal)));
            }
            if names.iter().all(|v| !used.contains(v)) {
                used.extend(names);
                break;
            }
        }
        if signal.name != original.name {
            if is_first {
                rename_signal_references(dbc, &msg, &original.name, &signal.name);
            }
            describe_renamed_signal(dbc, &msg, &original.name, &signal.name);
            dbc.messages[msg_index].signals[signal_index].name = signal.name;
        }
    }
}

/// The name itself, followed by the names to use instead if it clashes.
fn candidates(name: &str) -> impl Iterator<Item = String> + '_ {
    std::iter::once(name.to_string()).chain((2_u64..).map(move |v| format!("{name}_{v}")))
}

fn wrapper_method(switch_index: u64) -> String {
    multiplexed_enum_variant_wrapper_name(switch_index).to_snake_case()
}

/// All names generated for a signal that depend on the signal's name, except for its enum.
fn signal_names(
    msg_index: usize,
    msg: &Message,
    signal: &Signal,
    has_enum: bool,
    indexes: &BTreeSet<u64>,
    signal_indexes: &BTreeSet<u64>,
) -> Vec<(Scope, String)> {
    let field = signal.field_name();
    let mut names = Vec::new();

    if let Ok(name) = multiplex_enum_name(msg, signal) {
        names.push((Scope::Types, name));
        names.extend(
            indexes
                .iter()
                .filter_map(|&v| multiplexed_enum_variant_name(msg, signal, v).ok())
                .map(|v| (Scope::Types, v)),
        );
    }

    if ValType::try_from_signal(signal) != Some(ValType::Bool) {
        for suffix in ["MIN", "MAX"] {
            let name = format!("{}_{suffix}", field.to_uppercase());
            names.push((Scope::Consts(msg_index), name));
        }
    }

    let accessor = accessor_name_for(signal, has_enum);
    let mut methods = vec![
        format!("{field}_raw_val"),
        format!("set_{accessor}"),
        format!("set_{field}_raw_val"),
    ];
    if signal.multiplexer_indicator != Multiplexor {
        methods.push(accessor);
        if has_enum {
            methods.push(format!("{field}_phys_val"));
            methods.push(format!("set_{field}_phys_val"));
        }
    }
    let multiplexed_indexes = match signal.multiplexer_indicator {
        Multiplexor => {
            methods.push(format!("{field}_multiplexed"));
            vec![None]
        }
        Plain => vec![None],
        MultiplexedSignal(_) => signal_indexes.iter().copied().map(Some).collect(),
        // Not supported, which is an error when generating the code
        MultiplexorAndMultiplexedSignal(_) => vec![],
    };
    for index in multiplexed_indexes {
        names.extend(
            methods
                .iter()
                .map(|v| (Scope::Methods(msg_index, index), v.clone())),
        );
    }
    names
}

/// Use the new signal name everywhere the DBC file refers to it.
fn rename_signal_references(dbc: &mut Dbc, msg: &Message, from: &str, to: &str) {
    let rename = |id, name: &mut String| {
        if id == msg.id && name == from {
            *name = to.to_string();
        }
    };
    for v in &mut dbc.comments {
        if let Comment::Signal {
            message_id, name, ..
        } = v
        {
            rename(*message_id, name);
        }
    }
    for v in &mut dbc.value_descriptions {
        if let ValueDescription::Signal {
            message_id, name, ..
        } = v
        {
            rename(*message_id, name);
        }
    }
    for v in &mut dbc.attribute_values_signal {
        rename(v.message_id, &mut v.signal_name);
    }
    for v in &mut dbc.relation_attribute_values {
        if let AttributeValueForRelationType::NodeToSignal {
            message_id,
            signal_name,
            ..
        } = &mut v.details
        {
            rename(*message_id, signal_name);
        }
    }
    for v in &mut dbc.signal_extended_value_type_list {
        rename(v.message_id, &mut v.signal_name);
    }
    for v in &mut dbc.extended_multiplex {
        rename(v.message_id, &mut v.signal_name);
        rename(v.message_id, &mut v.multiplexor_signal_name);
    }
}

fn describe_renamed_message(dbc: &mut Dbc, msg_index: usize, original: &str) {
    let msg_id = dbc.messages[msg_index].id;
    let old = dbc.message_comment(msg_id).map(str::to_string);
    let comment = describe(original, old);
    // The first comment is used
    dbc.comments.insert(
        0,
        Comment::Message {
            id: msg_id,
            comment,
        },
    );
}

fn describe_renamed_signal(dbc: &mut Dbc, msg: &Message, original: &str, renamed: &str) {
    let old = dbc.signal_comment(msg.id, renamed).map(str::to_string);
    let comment = describe(original, old);
    dbc.comments.insert(
        0,
        Comment::Signal {
            message_id: msg.id,
            name: renamed.to_string(),
            comment,
        },
    );
}

/// Describe the original name, because it is what the users see in all other tools.
fn describe(original: &str, comment: Option<String>) -> String {
    let note = format!("Renamed from `{original}` to avoid a name clash.");
    comment.map_or(note.clone(), |v| format!("{note}\n\n{}", v.trim()))
}
