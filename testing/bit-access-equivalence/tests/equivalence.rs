//! Compare the generated signal accessors against a reference implementation using `bitvec`,
//! i.e. `Lsb0` bit ranges for little endian and `Msb0` bit ranges for big endian signals.
//!
//! Run in the default test profile, i.e. with overflow checks and debug assertions enabled,
//! so any arithmetic overflow in the generated code fails the test.

use bit_access_equivalence::{Case, MESSAGES};
use bitvec::prelude::*;

const ITERATIONS: usize = 40;

/// A small deterministic xorshift PRNG, so the test needs no extra dependencies.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// Payload for the given iteration: all-zero, all-one, alternating, then random.
    fn payload(&mut self, iteration: usize, frame: usize) -> Vec<u8> {
        (0..frame)
            .map(|_| match iteration {
                0 => 0,
                1 => 0xff,
                2 => 0xaa,
                3 => 0x55,
                _ => self.next().to_le_bytes()[0],
            })
            .collect()
    }

    /// Value to write: special values first, then random.
    fn value(&mut self, iteration: usize) -> u64 {
        match iteration {
            0 => u64::MAX,
            1 => 0,
            2 => 0x5555_5555_5555_5555,
            3 => 0xaaaa_aaaa_aaaa_aaaa,
            _ => self.next(),
        }
    }
}

/// Reference read: `bitvec` load/store on the signal bit range.
fn reference_get(case: &Case, payload: &[u8]) -> i128 {
    let (start, end) = (case.start, case.end);
    match (case.big_endian, case.signed) {
        (false, false) => i128::from(payload.view_bits::<Lsb0>()[start..end].load_le::<u64>()),
        (false, true) => i128::from(payload.view_bits::<Lsb0>()[start..end].load_le::<i64>()),
        (true, false) => i128::from(payload.view_bits::<Msb0>()[start..end].load_be::<u64>()),
        (true, true) => i128::from(payload.view_bits::<Msb0>()[start..end].load_be::<i64>()),
    }
}

/// Reference write: `bitvec` load/store on the signal bit range.
fn reference_set(case: &Case, payload: &mut [u8], value: u64) {
    let (start, end) = (case.start, case.end);
    if case.big_endian {
        payload.view_bits_mut::<Msb0>()[start..end].store_be(value);
    } else {
        payload.view_bits_mut::<Lsb0>()[start..end].store_le(value);
    }
}

#[test]
fn accessors_match_bitvec() {
    let mut rng = Rng(0x2545_f491_4f6c_dd1d);
    let mut values = Vec::new();
    let mut payloads = Vec::new();
    assert!(!MESSAGES.is_empty());
    for msg in MESSAGES {
        for i in 0..ITERATIONS {
            let payload = rng.payload(i, msg.frame);
            values.clear();
            (msg.get)(&payload, &mut values);
            assert_eq!(values.len(), msg.cases.len(), "{}", msg.name);
            for (case, &actual) in msg.cases.iter().zip(&values) {
                let expected = reference_get(case, &payload);
                assert_eq!(actual, expected, "read {} from {payload:02x?}", case.name);
            }

            let value = rng.value(i);
            payloads.clear();
            (msg.set)(&payload, value, &mut payloads);
            assert_eq!(payloads.len(), msg.cases.len(), "{}", msg.name);
            for (case, actual) in msg.cases.iter().zip(&payloads) {
                let mut expected = payload.clone();
                reference_set(case, &mut expected, value);
                assert_eq!(
                    actual, &expected,
                    "write {value:#x} to {} in {payload:02x?}",
                    case.name,
                );
            }
        }
    }
}
