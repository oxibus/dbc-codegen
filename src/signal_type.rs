use std::fmt::Display;

use IntSize::{Size8, Size16, Size32, Size64, Size128};
use ValType::{Bool, F32, F64, SignedInt, UnsignedInt};
use can_dbc::ValueType::{Signed, Unsigned};
use can_dbc::{NumericValue, Signal};

use crate::utils::is_integer;

#[derive(Debug, PartialEq, Copy, Clone)]
pub enum IntSize {
    Size8,
    Size16,
    Size32,
    Size64,
    Size128,
}

impl IntSize {
    pub(crate) fn bits(self) -> u8 {
        match self {
            Size8 => 8,
            Size16 => 16,
            Size32 => 32,
            Size64 => 64,
            Size128 => 128,
        }
    }

    pub(crate) fn from_size(size: u64) -> Self {
        match size {
            n if n <= 8 => Size8,
            n if n <= 16 => Size16,
            n if n <= 32 => Size32,
            _ => Size64,
        }
    }

    fn union(self, other: Self) -> Self {
        if self.bits() >= other.bits() {
            self
        } else {
            other
        }
    }
}

/// Types available in DBC signals
#[derive(Debug, PartialEq, Copy, Clone)]
pub enum ValType {
    Bool,
    F32,
    F64,
    UnsignedInt(IntSize),
    SignedInt(IntSize),
}

impl Display for ValType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Bool => write!(f, "bool"),
            UnsignedInt(v) => write!(f, "u{}", v.bits()),
            SignedInt(v) => write!(f, "i{}", v.bits()),
            F32 => write!(f, "f32"),
            F64 => write!(f, "f64"),
        }
    }
}

impl ValType {
    pub(crate) fn unsigned_to_signed(self) -> Option<Self> {
        if let UnsignedInt(size) = self {
            Some(SignedInt(size))
        } else {
            None
        }
    }

    /// The values that an integer type can hold, limited to `i128`.
    pub(crate) fn int_range(self) -> Option<(i128, i128)> {
        match self {
            SignedInt(size) => {
                let unused = 128u32.checked_sub(size.bits().into())?;
                Some((
                    i128::MIN.checked_shr(unused)?,
                    i128::MAX.checked_shr(unused)?,
                ))
            }
            UnsignedInt(size) => {
                let unused = 127u32.saturating_sub(size.bits().into());
                Some((0, i128::MAX.checked_shr(unused)?))
            }
            Bool | F32 | F64 => None,
        }
    }

    /// Convert the relevant parameters of a [`Signal`] into a Rust type.
    fn from_signal_range(signal: &Signal) -> Option<Self> {
        get_signal_value_range(signal).map(|(low, high)| Self::from_range(low, high))
    }
}

/// Find the range of raw values that fit into the signal's bits, or `None` if it is not 1 to 64 bits.
pub(crate) fn get_signal_raw_range(signal: &Signal) -> Option<(i128, i128)> {
    let signal_size: u32 = signal.size.try_into().ok()?;
    if !(1..=64).contains(&signal_size) {
        return None;
    }
    Some(match signal.value_type {
        Signed => {
            let n = 1i128.checked_shl(signal_size.saturating_sub(1))?;
            (n.checked_mul(-1)?, n.checked_sub(1)?)
        }
        Unsigned => (0, 1i128.checked_shl(signal_size)?.checked_sub(1)?),
    })
}

/// The raw value that a value description refers to, or `None` if it does not fit into the signal's bits.
/// Files often list the bits of a negative value as an unsigned number, or `-1` for all bits of an unsigned signal.
pub(crate) fn get_described_raw_value(signal: &Signal, value: i128) -> Option<i128> {
    let (low, high) = get_signal_raw_range(signal)?;
    let count = high.checked_sub(low)?.checked_add(1)?;
    let signed_low = count.checked_div(-2)?;
    if !(signed_low..count).contains(&value) {
        return None;
    }
    value
        .checked_sub(low)?
        .checked_rem_euclid(count)?
        .checked_add(low)
}

/// Using the signal's parameters, find the range of values that it spans,
/// or `None` if converting between raw and physical values can overflow `i128`.
fn get_signal_value_range(signal: &Signal) -> Option<(i128, i128)> {
    let (low, high) = get_signal_raw_range(signal)?;
    let (factor, offset) = get_int_scaling(signal)?;
    let range1 = apply_factor_and_offset(low, factor, offset)?;
    let range2 = apply_factor_and_offset(high, factor, offset)?;
    Some(sorted(range1, range2))
}

/// The factor and offset of a signal with an integer physical type, or `None` if they do not fit into `i128`.
pub(crate) fn get_int_scaling(signal: &Signal) -> Option<(i128, i128)> {
    let to_int = |v: f64| (v.abs() < i128::MAX as f64).then_some(v as i128);
    Some((to_int(signal.factor)?, to_int(signal.offset)?))
}

fn apply_factor_and_offset(input: i128, factor: i128, offset: i128) -> Option<i128> {
    input.checked_mul(factor)?.checked_add(offset)
}

impl ValType {
    /// Determine the smallest Rust integer type that can fit the range of values
    fn from_range(low: i128, high: i128) -> Self {
        if low < 0 {
            let lower_bound = match low {
                n if n >= i8::MIN.into() => Size8,
                n if n >= i16::MIN.into() => Size16,
                n if n >= i32::MIN.into() => Size32,
                n if n >= i64::MIN.into() => Size64,
                _ => Size128,
            };
            let upper_bound = match high {
                n if n <= i8::MAX.into() => Size8,
                n if n <= i16::MAX.into() => Size16,
                n if n <= i32::MAX.into() => Size32,
                n if n <= i64::MAX.into() => Size64,
                _ => Size128,
            };
            SignedInt(lower_bound.union(upper_bound))
        } else {
            UnsignedInt(match high {
                n if n <= u8::MAX.into() => Size8,
                n if n <= u16::MAX.into() => Size16,
                n if n <= u32::MAX.into() => Size32,
                n if n <= u64::MAX.into() => Size64,
                _ => Size128,
            })
        }
    }

    /// Determine the smallest rust integer that can fit the raw signal values.
    pub(crate) fn from_signal_int(signal: &Signal) -> Self {
        let size = IntSize::from_size(signal.size);
        if signal.value_type == Signed {
            SignedInt(size)
        } else {
            UnsignedInt(size)
        }
    }

    /// Determine the smallest unsigned rust integer with no fewer bits than the signal.
    pub(crate) fn from_signal_uint(signal: &Signal) -> Self {
        UnsignedInt(IntSize::from_size(signal.size))
    }
}

/// Whether the DBC file limits the values of a signal. By convention, `[0|0]` means that it does not.
pub(crate) fn has_limits(signal: &Signal) -> bool {
    let is_zero = |value| match value {
        NumericValue::Uint(v) => v == 0,
        NumericValue::Int(v) => v == 0,
        NumericValue::Double(v) => v == 0.0,
    };
    !(is_zero(signal.min) && is_zero(signal.max))
}

/// The DBC limits of a signal with an integer physical type, rounded inwards and clamped to that type.
/// If there is no integer between the limits, they are rounded outwards, which would otherwise reject all values.
/// Without limits, this is the range of values that the signal can have.
/// Files often have a rounded 64-bit limit, e.g. `1.84467440737096E+019`, which is over `u64::MAX`.
pub(crate) fn get_int_limits(signal: &Signal, typ: ValType) -> Option<(i128, i128)> {
    let (low, high) = typ.int_range()?;
    if !has_limits(signal) {
        return get_signal_value_range(signal);
    }
    // Round both ways, because it is only known after sorting which one is the minimum
    let floor_ceil = |value| match value {
        NumericValue::Uint(v) => (i128::from(v), i128::from(v)),
        NumericValue::Int(v) => (i128::from(v), i128::from(v)),
        NumericValue::Double(v) => (v.floor() as i128, v.ceil() as i128),
    };
    let ((_, min), (max, _)) = sorted(floor_ceil(signal.min), floor_ceil(signal.max));
    Some(sorted(min.clamp(low, high), max.clamp(low, high)))
}

/// The DBC limits of a signal with a float physical type.
/// Without limits, this is the range of values that the signal can have.
fn get_float_limits(signal: &Signal) -> Option<(f64, f64)> {
    if !has_limits(signal) {
        return get_float_value_range(signal);
    }
    let to_float = |value| match value {
        NumericValue::Uint(v) => v as f64,
        NumericValue::Int(v) => v as f64,
        NumericValue::Double(v) => v,
    };
    Some(sorted(to_float(signal.min), to_float(signal.max)))
}

/// The range of values that a signal with a float physical type can have.
fn get_float_value_range(signal: &Signal) -> Option<(f64, f64)> {
    let (low, high) = get_signal_raw_range(signal)?;
    let scale = |raw: i128| raw as f64 * signal.factor + signal.offset;
    Some(sorted(scale(low), scale(high)))
}

/// Some files have the minimum and maximum swapped, which would reject all values.
fn sorted<T: PartialOrd>(a: T, b: T) -> (T, T) {
    if b < a { (b, a) } else { (a, b) }
}

/// The minimum and maximum of a signal, as numbers that are valid literals of its physical type `typ`.
pub(crate) fn get_signal_limits(signal: &Signal, typ: ValType) -> Option<(String, String)> {
    Some(if let Some((min, max)) = get_int_limits(signal, typ) {
        (min.to_string(), max.to_string())
    } else {
        let (min, max) = get_float_limits(signal)?;
        (typ.float_digits(min), typ.float_digits(max))
    })
}

impl ValType {
    /// Digits of the closest finite value of this float type, never more than the type can represent.
    fn float_digits(self, value: f64) -> String {
        if self == F32 {
            (value as f32).clamp(f32::MIN, f32::MAX).to_string()
        } else {
            value.clamp(f64::MIN, f64::MAX).to_string()
        }
    }

    /// A literal of the closest finite value of this float type.
    pub(crate) fn float_literal(self, value: f64) -> String {
        format!("{}_{self}", self.float_digits(value))
    }
}

/// How far a DBC limit can be from a raw value to stand for it, in raw units. Files often round the
/// limits, e.g. 511.992 for 511.9921875.
const LIMIT_TOLERANCE: f64 = 0.1;

/// Like [`get_signal_limits`], but includes the values that the getter returns at the limits.
/// They can be slightly out of range, e.g. 62.300003 for 1023 * 0.1 - 40, and must be valid for the setter.
pub(crate) fn get_setter_limits(signal: &Signal, typ: ValType) -> Option<(String, String)> {
    if !matches!(typ, F32 | F64) {
        return get_signal_limits(signal, typ);
    }
    let (min, max) = get_float_limits(signal)?;
    let (low, high) = get_signal_raw_range(signal)?;
    let getter_value = |limit: f64| {
        let exact = (limit - signal.offset) / signal.factor;
        let raw = exact.round();
        if (raw - exact).abs() > LIMIT_TOLERANCE {
            return limit;
        }
        let raw = (raw as i128).clamp(low, high);
        // The same calculation as in the generated code
        if typ == F32 {
            f64::from(raw as f32 * signal.factor as f32 + signal.offset as f32)
        } else {
            raw as f64 * signal.factor + signal.offset
        }
    };
    let min = min.min(getter_value(min));
    let max = max.max(getter_value(max));
    Some((typ.float_digits(min), typ.float_digits(max)))
}

/// Whether both limits from [`get_setter_limits`] convert to raw values that the signal can have.
/// Scaling and rounding never change the order of values, so then everything between them fits too.
/// `above` and `below` are the exclusive limits of the raw value before rounding.
pub(crate) fn setter_limits_fit(
    signal: &Signal,
    typ: ValType,
    above: f64,
    below: f64,
) -> Option<bool> {
    let (low, high) = get_signal_raw_range(signal)?;
    // The same calculation as in the generated code
    let fits = |limit: f64| {
        let (raw, rounded) = if typ == F32 {
            let raw = (limit as f32 - signal.offset as f32) / signal.factor as f32;
            (
                f64::from(raw),
                (raw + 0.499_999_97_f32.copysign(raw)) as i128,
            )
        } else {
            let raw = (limit - signal.offset) / signal.factor;
            (
                raw,
                (raw + 0.499_999_999_999_999_94_f64.copysign(raw)) as i128,
            )
        };
        raw > above && raw < below && (low..=high).contains(&rounded)
    };
    let (min, max) = get_setter_limits(signal, typ)?;
    Some(fits(min.parse().ok()?) && fits(max.parse().ok()?))
}

/// Like [`get_signal_limits`], but without the values that do not fit into the bits of the signal.
/// The result is never an empty range, even if none of the values fit.
pub(crate) fn get_settable_limits(signal: &Signal) -> Option<(String, String)> {
    let typ = ValType::from_signal(signal);
    Some(if let Some((min, max)) = get_int_limits(signal, typ) {
        let (low, high) = get_signal_value_range(signal)?;
        let min = min.max(low);
        (min.to_string(), max.min(high).max(min).to_string())
    } else {
        let (min, max) = get_float_limits(signal)?;
        let (low, high) = get_float_value_range(signal)?;
        let min = min.max(low);
        let max = max.min(high).max(min);
        (typ.float_digits(min), typ.float_digits(max))
    })
}

/// The smallest integer type for converting between raw and physical values without overflow.
/// It holds the physical type, the raw values, the raw values times the factor, and the offset.
pub(crate) fn get_scaling_type(signal: &Signal) -> Option<ValType> {
    let (low, high) = get_signal_raw_range(signal)?;
    let (typ_low, typ_high) = ValType::from_signal(signal).int_range()?;
    let (factor, offset) = get_int_scaling(signal)?;
    let values = [
        low,
        high,
        apply_factor_and_offset(low, factor, 0)?,
        apply_factor_and_offset(high, factor, 0)?,
        // The generated code adds or subtracts the absolute value
        offset.checked_abs()?,
        typ_low,
        typ_high,
    ];
    Some(ValType::from_range(
        values.into_iter().min()?,
        values.into_iter().max()?,
    ))
}

/// Up to this many bits, scaling a raw value and back as `f32` is off by less than half a raw unit,
/// so rounding results in the same raw value. The limit is conservative, and verified by tests.
const F32_EXACT_BITS: f64 = 21.0;

/// Like [`F32_EXACT_BITS`], for `f64`.
pub(crate) const F64_EXACT_BITS: f64 = 50.0;

/// How many bits a float needs to represent all raw values of the signal together with its offset.
/// Infinite or `NaN` if the factor is zero.
pub(crate) fn get_float_bits(signal: &Signal) -> Option<f64> {
    let (low, high) = get_signal_raw_range(signal)?;
    let raw_span = high.checked_sub(low)? as f64;
    let span = raw_span + (signal.offset / signal.factor).abs();
    Some(span.log2().ceil())
}

fn is_float_signal(signal: &Signal) -> bool {
    !is_integer(signal.offset) || !is_integer(signal.factor)
}

/// Whether the signal has no scaling applied, i.e. its raw and physical values are identical.
/// The float comparison to exact values is intentional.
#[allow(clippy::float_cmp)]
pub(crate) fn is_unscaled(signal: &Signal) -> bool {
    signal.factor == 1.0 && signal.offset == 0.0
}

/// Whether the signal is a single bit with a physical value of 0 if it is set, and 1 if it is not.
pub(crate) fn is_inverted_bit(signal: &Signal) -> bool {
    get_bit_values(signal) == Some((1.0, 0.0))
}

/// Whether the signal is a single bit that is either true or false. A set signed bit is -1.
fn is_bool(signal: &Signal) -> bool {
    match get_bit_values(signal) {
        Some((0.0, 1.0) | (1.0, 0.0)) => true,
        // A factor of zero makes no sense, so the scaling is ignored
        Some(_) => is_unscaled(signal) || signal.factor == 0.0,
        None => false,
    }
}

/// The physical values of a single bit if it is not set, and if it is.
fn get_bit_values(signal: &Signal) -> Option<(f64, f64)> {
    let set = if signal.value_type == Signed {
        -1.0
    } else {
        1.0
    };
    (signal.size == 1).then_some((signal.offset, set * signal.factor + signal.offset))
}

impl ValType {
    /// Get the Rust type for a signal, or `None` if its values cannot be represented.
    pub(crate) fn try_from_signal(signal: &Signal) -> Option<Self> {
        if is_bool(signal) {
            Some(Bool)
        } else if is_float_signal(signal) {
            // If there is any scaling needed, go for float
            let is_exact = get_float_bits(signal)? <= F32_EXACT_BITS;
            Some(if is_exact { F32 } else { F64 })
        } else {
            Self::from_signal_range(signal)
        }
    }

    /// Get the Rust type for a signal
    pub(crate) fn from_signal(signal: &Signal) -> Self {
        // FIXME: don't panic here
        Self::try_from_signal(signal).unwrap_or_else(|| {
            panic!(
                "Signal {} could not be represented as a Rust integer",
                signal.name,
            );
        })
    }
}

#[cfg(test)]
mod tests {
    use can_dbc::{ByteOrder, MultiplexIndicator, ValueType};

    use super::*;

    fn signal(sign: ValueType, signal_size: u32, factor: i64, offset: i64) -> Signal {
        Signal {
            name: String::new(),
            start_bit: 0,
            size: u64::from(signal_size),
            byte_order: ByteOrder::LittleEndian,
            value_type: sign,
            factor: factor as f64,
            offset: offset as f64,
            min: NumericValue::Double(0.0),
            max: NumericValue::Double(0.0),
            unit: String::new(),
            receivers: vec![],
            multiplexer_indicator: MultiplexIndicator::Plain,
        }
    }

    #[test]
    fn test_get_signal_value_range() {
        assert_eq!(
            get_signal_value_range(&signal(Unsigned, 4, 1, 0)),
            Some((0, 15))
        );
        assert_eq!(
            get_signal_value_range(&signal(Unsigned, 32, -1, 0)),
            Some((-i128::from(u32::MAX), 0))
        );
        assert_eq!(
            get_signal_value_range(&signal(Unsigned, 12, 1, -1000)),
            Some((-1000, 3095))
        );
        assert_eq!(
            get_signal_value_range(&signal(Signed, 0, 1, 0)),
            None,
            "0 bit signal should be invalid",
        );
    }

    #[test]
    fn test_get_described_raw_value() {
        let raw = |sign, size, value| get_described_raw_value(&signal(sign, size, 1, 0), value);
        assert_eq!(raw(Unsigned, 8, 255), Some(255));
        assert_eq!(raw(Unsigned, 8, 256), None);
        assert_eq!(raw(Unsigned, 8, -1), Some(255));
        assert_eq!(raw(Unsigned, 8, -128), Some(128));
        assert_eq!(raw(Unsigned, 8, -129), None);
        assert_eq!(raw(Signed, 8, 127), Some(127));
        assert_eq!(raw(Signed, 8, 128), Some(-128));
        assert_eq!(raw(Signed, 8, 255), Some(-1));
        assert_eq!(raw(Signed, 8, 256), None);
        assert_eq!(raw(Signed, 8, -128), Some(-128));
        assert_eq!(raw(Signed, 8, -129), None);
        assert_eq!(raw(Unsigned, 1, -1), Some(1));
        assert_eq!(raw(Signed, 1, 1), Some(-1));
        assert_eq!(raw(Unsigned, 64, -1), Some(u64::MAX.into()));
        assert_eq!(raw(Unsigned, 64, u64::MAX.into()), Some(u64::MAX.into()));
        assert_eq!(raw(Signed, 64, u64::MAX.into()), Some(-1));
        assert_eq!(raw(Signed, 64, i64::MIN.into()), Some(i64::MIN.into()));
    }

    #[test]
    fn test_from_range() {
        assert_eq!(ValType::from_range(0, 255), UnsignedInt(Size8));
        assert_eq!(ValType::from_range(-1, 127), SignedInt(Size8));
        assert_eq!(ValType::from_range(-1, 128), SignedInt(Size16));
        assert_eq!(ValType::from_range(-1, 255), SignedInt(Size16));
        assert_eq!(ValType::from_range(-65535, 0), SignedInt(Size32));
        assert_eq!(ValType::from_range(-129, -127), SignedInt(Size16));
        assert_eq!(ValType::from_range(0, 1i128 << 65), UnsignedInt(Size128));
        assert_eq!(ValType::from_range(-(1i128 << 65), 0), SignedInt(Size128));
    }

    #[test]
    fn test_int_range() {
        let range = |typ: ValType| typ.int_range().unwrap();
        assert_eq!(range(SignedInt(Size8)), (-128, 127));
        assert_eq!(range(UnsignedInt(Size64)), (0, u64::MAX.into()));
        assert_eq!(range(SignedInt(Size128)), (i128::MIN, i128::MAX));
        assert_eq!(range(UnsignedInt(Size128)), (0, i128::MAX));
    }

    #[test]
    fn test_get_signal_limits() {
        let limits = |size, min: &str, max: &str| {
            let (min, max) = (min.parse().unwrap(), max.parse().unwrap());
            let signal = Signal {
                min,
                max,
                ..signal(Signed, size, 1, 0)
            };
            let (min, max) = get_signal_limits(&signal, ValType::from_signal(&signal)).unwrap();
            format!("{min}..={max}")
        };
        assert_eq!(limits(8, "-5", "5"), "-5..=5");
        assert_eq!(limits(8, "-1000", "1000"), "-128..=127");
        assert_eq!(limits(8, "-2.5", "2.5"), "-2..=2");
        assert_eq!(limits(8, "5", "-5"), "-5..=5");
        assert_eq!(limits(8, "2.5", "-2.5"), "-2..=2");
        assert_eq!(limits(8, "5.5", "5"), "5..=5");
        assert_eq!(limits(8, "0.2", "0.8"), "0..=1", "no integer in range");
        assert_eq!(limits(8, "-3.4E+038", "3.4E+038"), "-128..=127");
        assert_eq!(
            limits(64, "-9.22337203685478E+018", "9.22337203685478E+018"),
            "-9223372036854775808..=9223372036854775807"
        );
        let swapped = Signal {
            min: NumericValue::Double(0.5),
            max: NumericValue::Double(-0.5),
            factor: 0.5,
            ..signal(Signed, 8, 1, 0)
        };
        assert_eq!(
            get_signal_limits(&swapped, F32),
            Some(("-0.5".into(), "0.5".into()))
        );
        // Without limits, the signal can have any value that fits into its bits
        assert_eq!(limits(8, "0", "0"), "-128..=127");
        assert_eq!(limits(12, "0", "0.0"), "-2048..=2047");
    }

    #[test]
    fn test_float_type_depends_on_bits() {
        let typ = |size, offset| {
            ValType::from_signal(&Signal {
                factor: 0.5,
                offset,
                ..signal(Unsigned, size, 1, 0)
            })
        };
        assert_eq!(typ(21, 0.0), F32);
        assert_eq!(typ(22, 0.0), F64);
        assert_eq!(typ(8, 1000.0), F32);
        assert_eq!(typ(8, -2_000_000.0), F64);
    }

    #[test]
    fn test_from_signal_range() {
        let typ = ValType::from_signal_range(&signal(Signed, 8, 1, 0));
        assert_eq!(typ, Some(SignedInt(Size8)));
        let typ = ValType::from_signal_range(&signal(Signed, 8, 2, 0));
        assert_eq!(typ, Some(SignedInt(Size16)));
        let typ = ValType::from_signal_range(&signal(Signed, 63, 1, 0));
        assert_eq!(typ, Some(SignedInt(Size64)));
        let typ = ValType::from_signal_range(&signal(Unsigned, 64, -1, 0));
        assert_eq!(typ, Some(SignedInt(Size128)));
        let typ = ValType::from_signal_range(&Signal {
            offset: 2f64.powi(64),
            ..signal(Unsigned, 8, 1, 0)
        });
        assert_eq!(typ, Some(UnsignedInt(Size128)));
        let typ = ValType::from_signal_range(&signal(Unsigned, 65, 1, 0));
        assert_eq!(typ, None, "Not valid DBC, it's more than 64 bits");
    }
}
