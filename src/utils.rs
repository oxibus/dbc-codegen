use anyhow::{Result, ensure};
use can_dbc::MultiplexIndicator::Multiplexor;
use can_dbc::{Message, Signal};
use heck::{ToPascalCase, ToSnakeCase};

use crate::keywords;

pub fn enum_name(msg: &Message, signal: &Signal) -> String {
    // this turns signal `_4DRIVE` into `4drive`
    let signal_name = signal
        .name
        .trim_start_matches(|c: char| c.is_ascii_punctuation())
        .to_pascal_case();
    let msg_name = enum_variant_name(&msg.name);

    format!("{msg_name}{signal_name}")
}

pub fn multiplexed_enum_variant_wrapper_name(switch_index: u64) -> String {
    format!("M{switch_index}")
}

pub fn multiplex_enum_name(msg: &Message, multiplexor: &Signal) -> Result<String> {
    ensure!(
        matches!(multiplexor.multiplexer_indicator, Multiplexor),
        "signal {multiplexor:?} is not the multiplexor",
    );
    Ok(format!("{}Index", multiplex_prefix(msg, multiplexor)))
}

pub fn multiplexed_enum_variant_name(
    msg: &Message,
    multiplexor: &Signal,
    switch_index: u64,
) -> Result<String> {
    ensure!(
        matches!(multiplexor.multiplexer_indicator, Multiplexor),
        "signal {multiplexor:?} is not the multiplexor",
    );

    let prefix = multiplex_prefix(msg, multiplexor);
    Ok(format!("{prefix}M{switch_index}"))
}

fn multiplex_prefix(msg: &Message, multiplexor: &Signal) -> String {
    let msg_name = msg.name.to_pascal_case();
    // Message `_4DRIVE` becomes `4Drive`, which is not a valid type name
    let prefix = if msg_name.starts_with(|c: char| c.is_ascii_digit()) {
        "X"
    } else {
        ""
    };
    format!("{prefix}{msg_name}{}", multiplexor.name.to_pascal_case())
}

pub trait SignalExt {
    fn field_name(&self) -> String;
}

impl SignalExt for Signal {
    fn field_name(&self) -> String {
        sanitize_name(&self.name, "x", ToSnakeCase::to_snake_case)
    }
}

pub trait MessageExt {
    fn type_name(&self) -> String;
}

impl MessageExt for Message {
    fn type_name(&self) -> String {
        sanitize_name(&self.name, "X", ToPascalCase::to_pascal_case)
    }
}

pub fn node_field_name(name: &str) -> String {
    sanitize_name(name, "x", ToSnakeCase::to_snake_case)
}

pub fn sanitize_name(x: &str, prefix: &str, to_case: fn(&str) -> String) -> String {
    // Unlike Rust, `heck` treats all numeric characters as a part of the name, e.g. `²`
    let name = to_case(x).replace(|c| !unicode_ident::is_xid_continue(c), "");
    if keywords::is_keyword(x)
        || keywords::is_generated_keyword(&name)
        || !x.starts_with(|c: char| c.is_ascii_alphabetic())
    {
        format!("{prefix}{name}")
    } else {
        name
    }
}

pub fn type_name(x: &str) -> String {
    sanitize_name(x, "X", ToPascalCase::to_pascal_case)
}

pub fn enum_variant_name(x: &str) -> String {
    type_name(x) // enum variant and type encoding are identical
}

/// The enum variant for a value description. `Other` is reserved for values without one.
pub fn value_variant_name(description: &str) -> String {
    let name = enum_variant_name(&spell_signs(description));
    if name == "Other" {
        format!("X{name}")
    } else {
        name
    }
}

/// Replace the signs of numbers with words, because names cannot have symbols: `-5V` is `Minus_5V`.
/// Keeps hyphens and ranges like `0-5`, and `+/-5` because it is both.
fn spell_signs(description: &str) -> String {
    let mut result = String::with_capacity(description.len());
    for (index, c) in description.char_indices() {
        let (before, rest) = description.split_at(index);
        let is_sign = || {
            let number = rest[1..].trim_start_matches('.');
            number.starts_with(|v: char| v.is_ascii_digit())
                && !before.ends_with(|v: char| v.is_alphanumeric() || v == '+' || v == '-')
                && !before.ends_with("+/")
        };
        match c {
            '+' if is_sign() => result.push_str("Plus_"),
            '-' if is_sign() => result.push_str("Minus_"),
            _ => result.push(c),
        }
    }
    result
}

/// Check if a floating point value is an integer
pub fn is_integer(val: f64) -> bool {
    val.fract().abs() < f64::EPSILON
}

/// Check whether `s` is usable as a Rust identifier (const or field name).
/// `syn` accepts exactly valid, non-keyword identifiers, so it also rejects
/// keywords, the bare wildcard `_`, and anything not identifier-shaped.
pub fn is_valid_ident(s: &str) -> bool {
    syn::parse_str::<syn::Ident>(s).is_ok()
}

/// Check whether `s` is valid with no lowercase letters.
pub fn is_screaming_snake_case(s: &str) -> bool {
    is_valid_ident(s) && !s.bytes().any(|b| b.is_ascii_lowercase())
}

/// Check whether `s` is a usable Rust type path, e.g. `crate::Foo`.
/// `syn` validates the whole path (including generics), while we
/// reject a qualified self-type (`<T as Trait>::X`) and a leading `::`,
/// since neither makes sense as an emitted constant's type.
pub fn is_valid_type_path(s: &str) -> bool {
    matches!(
        syn::parse_str::<syn::TypePath>(s),
        Ok(tp) if tp.qself.is_none() && tp.path.leading_colon.is_none()
    )
}

#[cfg(test)]
mod tests {
    use heck::{ToPascalCase, ToSnakeCase};

    use super::{
        is_screaming_snake_case, is_valid_ident, is_valid_type_path, sanitize_name,
        value_variant_name,
    };

    #[test]
    fn sanitized_names() {
        let field = |name| sanitize_name(name, "x", ToSnakeCase::to_snake_case);
        assert_eq!(field("Speed"), "speed");
        assert_eq!(field("Gen"), "xgen");
        assert_eq!(field("type_"), "xtype");
        assert_eq!(field("_4Drive"), "x4drive");
        let variant = |name| sanitize_name(name, "X", ToPascalCase::to_pascal_case);
        assert_eq!(variant("Self_"), "XSelf");
        assert_eq!(variant("Gen"), "Gen");
        assert_eq!(variant("False."), "False");
        assert_eq!(variant("m/s²"), "MS");
        assert_eq!(variant("²"), "X");
        assert_eq!(variant("geöffnet"), "Geöffnet");
    }

    #[test]
    fn signs_of_numbers() {
        for (description, name) in [
            ("+5V", "Plus5v"),
            ("-5V", "Minus5v"),
            ("-.5", "Minus5"),
            ("Dist -1", "DistMinus1"),
            ("-10kph or -5mph", "Minus10kphOrMinus5mph"),
            ("-5/-3", "Minus5Minus3"),
            // Not a sign, or not of a number
            ("0-5V", "X05v"),
            ("AL1000-8A", "Al10008a"),
            ("Temp - 5", "Temp5"),
            ("KS+", "Ks"),
            ("+/-5V", "X5v"),
            ("+-5V", "X5v"),
        ] {
            assert_eq!(value_variant_name(description), name, "{description}");
        }
    }

    #[test]
    fn idents() {
        assert!(is_valid_ident("data_id"));
        assert!(is_valid_ident("E2E"));
        assert!(!is_valid_ident("1bad"));
        assert!(!is_valid_ident("_"));
        assert!(!is_valid_ident("type")); // keyword
        assert!(!is_valid_ident("with-dash"));
    }

    #[test]
    fn screaming_snake_case() {
        assert!(is_screaming_snake_case("E2E_DATA_ID"));
        assert!(!is_screaming_snake_case("mixedCase"));
        assert!(!is_screaming_snake_case("new"));
    }

    #[test]
    fn type_paths() {
        assert!(is_valid_type_path("data_protection::E2EDataIdInfo"));
        assert!(is_valid_type_path("crate::Foo"));
        assert!(is_valid_type_path("my::Wrapper<u8>")); // generics now accepted
        assert!(!is_valid_type_path("1bad::Type")); // digit-leading segment
        assert!(!is_valid_type_path("")); // empty
        assert!(!is_valid_type_path("::foo")); // leading `::`
        assert!(!is_valid_type_path("<T as Trait>::X")); // qualified self-type
    }
}
