//! Generate code that reads and writes signal bits in a message payload.
//!
//! The generated code uses plain shift and mask operations on the payload bytes, so it needs no
//! dependencies, is `no_std` and alloc-free, and cannot panic: all byte indices are constants
//! within the `[u8; N]` payload array (validated by the generator), all shift amounts are
//! constants smaller than the width of the shifted type. It also has no `as` casts, which could hide
//! an unintended loss of data.

use std::collections::BTreeMap;
use std::fmt::Display;
use std::io::Write;

use anyhow::{Context as _, Result};
use can_dbc::ByteOrder;

use crate::signal_type::{IntSize, ValType};

/// The part of a signal stored in a single payload byte.
#[derive(Debug, PartialEq, Eq)]
struct Chunk {
    /// Index of the payload byte.
    byte: u64,
    /// Position of the lowest chunk bit within the byte (0 = least significant bit).
    shift: u64,
    /// Position of the lowest chunk bit within the signal value.
    pos: u64,
    /// Mask of the chunk bits within the payload byte.
    mask: u8,
}

/// Split the signal bit range `start..end` into per-byte chunks.
///
/// The bit range uses the numbering produced by `le_start_end_bit` and `be_start_end_bit`
/// (the same ranges as `bitvec` slices of a byte slice viewed as `Lsb0` or `Msb0` bits):
/// - little endian (Intel): `Lsb0` numbering, i.e. bit `i` is bit `i % 8` of byte `i / 8`,
///   and the first bit of the range is the least significant bit of the value.
/// - big endian (Motorola): `Msb0` numbering, i.e. bit `i` is bit `7 - i % 8` of byte `i / 8`,
///   and the last bit of the range is the least significant bit of the value.
fn chunks(byte_order: ByteOrder, start: u64, end: u64) -> Result<Vec<Chunk>> {
    let err = "calculating signal chunks";
    let last_bit = end.checked_sub(1).context(err)?;
    let mut result = Vec::new();
    for byte in start / 8..=last_bit / 8 {
        let byte_start = byte.checked_mul(8).context(err)?;
        let byte_end = byte_start.checked_add(8).context(err)?;
        let lo = start.max(byte_start);
        let hi = end.min(byte_end);
        // Unused bits below and above the chunk, in the bit numbering of the byte order
        let before = lo.checked_sub(byte_start).context(err)?;
        let after = byte_end.checked_sub(hi).context(err)?;
        let (shift, unused_high, pos) = match byte_order {
            ByteOrder::LittleEndian => (before, after, lo.checked_sub(start)),
            ByteOrder::BigEndian => (after, before, end.checked_sub(hi)),
        };
        let high = u8::MAX.checked_shr(unused_high as u32).context(err)?;
        let low = u8::MAX.checked_shl(shift as u32).context(err)?;
        result.push(Chunk {
            byte,
            shift,
            pos: pos.context(err)?,
            mask: high & low,
        });
    }
    Ok(result)
}

/// A generated expression. Compound (binary operator) expressions are parenthesized
/// only when used as an operand, to avoid `unused_parens` warnings in the generated code.
struct Expr {
    code: String,
    compound: bool,
}

impl Expr {
    fn atom(code: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            compound: false,
        }
    }

    fn compound(code: String) -> Self {
        Self {
            code,
            compound: true,
        }
    }

    /// The expression as an operand of a binary operator or a method call.
    fn operand(&self) -> String {
        if self.compound {
            format!("({})", self.code)
        } else {
            self.code.clone()
        }
    }

    fn binary(&self, op: &str, rhs: impl Display) -> Self {
        Self::compound(format!("{} {op} {rhs}", self.operand()))
    }

    fn method(&self, call: &str) -> Self {
        Self::atom(format!("{}.{call}", self.operand()))
    }
}

/// Generate an expression reading the signal bits `start..end` from `self.raw` as an integer of the
/// given size, which must be the smallest one that fits the signal.
/// If `signed`, the value is sign-extended from the most significant signal bit.
pub(crate) fn read_expr(
    byte_order: ByteOrder,
    start: u64,
    end: u64,
    size: IntSize,
    signed: bool,
) -> Result<String> {
    let uint = ValType::UnsignedInt(size);
    let mut terms = Vec::new();
    for chunk in chunks(byte_order, start, end)? {
        let mut term = Expr::atom(format!("self.raw[{}]", chunk.byte));
        if chunk.shift > 0 {
            term = term.binary(">>", chunk.shift);
        }
        // The shift already drops the bits below the chunk
        if chunk.mask.leading_zeros() > 0 {
            let mask = chunk.mask >> chunk.mask.trailing_zeros();
            term = term.binary("&", format_args!("0x{mask:02x}"));
        }
        if size != IntSize::Size8 {
            term = Expr::atom(format!("{uint}::from({})", term.code));
        }
        if chunk.pos > 0 {
            term = term.binary("<<", chunk.pos);
        }
        terms.push(term);
    }
    let mut value = if terms.len() == 1 {
        terms.remove(0)
    } else {
        let terms: Vec<_> = terms.iter().map(Expr::operand).collect();
        Expr::compound(terms.join(" | "))
    };

    if signed {
        value = value.method("cast_signed()");
        let unused = end
            .checked_sub(start)
            .and_then(|len| u64::from(size.bits()).checked_sub(len))
            .context("signal does not fit into its integer type")?;
        if unused > 0 {
            value = value.binary("<<", unused).binary(">>", unused);
        }
    }
    Ok(value.code)
}

/// Generate statements writing the low bits of `value`, an unsigned integer of the given size, to
/// the signal bits `start..end` in `self.raw`, leaving all other payload bits unchanged.
/// Value bits above the signal size are ignored.
pub(crate) fn write_stmts(
    w: &mut impl Write,
    byte_order: ByteOrder,
    start: u64,
    end: u64,
    size: IntSize,
) -> Result<()> {
    for Chunk {
        byte,
        shift,
        pos,
        mask,
    } in chunks(byte_order, start, end)?
    {
        let mut part = Expr::atom("value");
        if pos > 0 {
            part = part.binary(">>", pos);
        }
        if size != IntSize::Size8 {
            // The lowest byte of the shifted value
            part = part.method("to_le_bytes()[0]");
        }
        if mask == u8::MAX {
            writeln!(w, "self.raw[{byte}] = {};", part.code)?;
        } else {
            if shift > 0 {
                part = part.binary("<<", shift);
            }
            let keep = !mask;
            let part = part.binary("&", format_args!("0x{mask:02x}"));
            writeln!(
                w,
                "self.raw[{byte}] = (self.raw[{byte}] & 0x{keep:02x}) | {};",
                part.operand(),
            )?;
        }
    }
    Ok(())
}

/// Add the signal bits `start..end` to the masks of the payload bytes, or remove them if not `include`.
pub(crate) fn update_mask(
    mask: &mut BTreeMap<u64, u8>,
    byte_order: ByteOrder,
    start: u64,
    end: u64,
    include: bool,
) -> Result<()> {
    for chunk in chunks(byte_order, start, end)? {
        let byte_mask = mask.entry(chunk.byte).or_default();
        if include {
            *byte_mask |= chunk.mask;
        } else {
            *byte_mask &= !chunk.mask;
        }
    }
    Ok(())
}

/// Generate statements copying the bits in the mask from `value.raw` to `self.raw`, leaving all
/// other payload bits unchanged.
pub(crate) fn copy_stmts(w: &mut impl Write, mask: &BTreeMap<u64, u8>) -> Result<()> {
    for (byte, &mask) in mask {
        match mask {
            0 => {}
            u8::MAX => writeln!(w, "self.raw[{byte}] = value.raw[{byte}];")?,
            _ => {
                let keep = !mask;
                writeln!(
                    w,
                    "self.raw[{byte}] = (self.raw[{byte}] & 0x{keep:02x}) | (value.raw[{byte}] & 0x{mask:02x});",
                )?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use ByteOrder::{BigEndian, LittleEndian};
    use IntSize::{Size8, Size16};

    use super::*;

    #[test]
    fn signal_chunks() {
        let chunk = |byte, shift, pos, mask| Chunk {
            byte,
            shift,
            pos,
            mask,
        };
        assert_eq!(
            chunks(LittleEndian, 4, 16).unwrap(),
            [chunk(0, 4, 0, 0xf0), chunk(1, 0, 4, 0xff)]
        );
        assert_eq!(
            chunks(BigEndian, 4, 16).unwrap(),
            [chunk(0, 0, 8, 0x0f), chunk(1, 0, 0, 0xff)]
        );
        // A 64-bit signal can span 9 bytes
        let c = chunks(BigEndian, 3, 67).unwrap();
        assert_eq!(c.len(), 9);
        assert_eq!(c[0], chunk(0, 0, 59, 0x1f));
        assert_eq!(c[8], chunk(8, 5, 0, 0xe0));
    }

    #[test]
    fn read_expressions() {
        let read =
            |order, start, end, size, signed| read_expr(order, start, end, size, signed).unwrap();
        assert_eq!(read(LittleEndian, 8, 16, Size8, false), "self.raw[1]");
        assert_eq!(
            read(LittleEndian, 10, 13, Size8, false),
            "(self.raw[1] >> 2) & 0x07"
        );
        assert_eq!(
            read(LittleEndian, 10, 13, Size8, true),
            "(((self.raw[1] >> 2) & 0x07).cast_signed() << 5) >> 5"
        );
        assert_eq!(
            read(LittleEndian, 4, 16, Size16, false),
            "u16::from(self.raw[0] >> 4) | (u16::from(self.raw[1]) << 4)"
        );
        assert_eq!(
            read(BigEndian, 4, 16, Size16, false),
            "(u16::from(self.raw[0] & 0x0f) << 8) | u16::from(self.raw[1])"
        );
    }

    #[test]
    fn write_statements() {
        let write = |order, start, end, size| {
            let mut out = Vec::new();
            write_stmts(&mut out, order, start, end, size).unwrap();
            String::from_utf8(out).unwrap()
        };
        assert_eq!(write(LittleEndian, 8, 16, Size8), "self.raw[1] = value;\n");
        assert_eq!(
            write(LittleEndian, 10, 13, Size8),
            "self.raw[1] = (self.raw[1] & 0xe3) | ((value << 2) & 0x1c);\n"
        );
        assert_eq!(
            write(BigEndian, 4, 16, Size16),
            "self.raw[0] = (self.raw[0] & 0xf0) | ((value >> 8).to_le_bytes()[0] & 0x0f);\n\
             self.raw[1] = value.to_le_bytes()[0];\n"
        );
    }
}
