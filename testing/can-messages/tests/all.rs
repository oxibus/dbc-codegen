#![expect(
    clippy::float_cmp,
    clippy::excessive_precision,
    clippy::unreadable_literal
)]

use can_messages::{
    Amet, Bar, BarFour, BarThree, BarType, CanError, Foo, LargerIntsWithOffsets, MsgExtendedId,
    MultiplexTest, MultiplexTestMultiplexorIndex, MultiplexTestMultiplexorM0, NegativeFactorTest,
    RangesWiderThanSignals, ScaledSignals, ScaledSignalsState, TruncatedBeSignal,
    TruncatedLeSignal,
};
use embedded_can::{ExtendedId, Id, StandardId};

#[test]
fn check_range_value_error() {
    let result = Bar::new(1, 2.0, BarThree::Onest, BarFour::_Other(4), BarType::X1on);
    assert_eq!(
        result.unwrap_err(),
        CanError::ParameterOutOfRange {
            message_id: Id::Standard(StandardId::new(512).unwrap())
        }
    );
}

#[test]
fn check_range_value_valid() {
    let result = Bar::new(1, 2.0, BarThree::Onest, BarFour::Onest, BarType::X1on);
    assert!(result.is_ok());
}

#[test]
fn check_min_max_values() {
    // min/max copy-pasted from example.dbc:
    // BO_ 256 Foo: 4 Lorem
    //    SG_ Voltage : 16|16@1+ (0.000976562,0) [0E-009|63.9990234375] "V" Vector__XXX
    //    SG_ Current : 0|16@1- (0.0625,0) [-2048|2047.9375] "A" Vector__XXX
    assert_eq!(Foo::VOLTAGE_MIN, 0.0);
    assert_eq!(Foo::VOLTAGE_MAX, 63.9990234375);
    assert_eq!(Foo::CURRENT_MIN, -2048.0);
    assert_eq!(Foo::CURRENT_MAX, 2047.9375);
}

#[test]
fn pack_unpack_message() {
    let mut result = Foo::new(63.9990234375, 10.0).unwrap();
    assert_eq!(result.voltage(), 63.99899);
    assert_eq!(result.current(), 10.0);
    assert_eq!(result.current_raw_val(), 160);

    result.set_current_raw_val(-32);
    assert_eq!(result.current_raw_val(), -32);
    assert_eq!(result.current(), -2.0);

    result.set_current(10.0).unwrap();
    assert_eq!(result.current_raw_val(), 160);
}

#[test]
fn pack_unpack_message_negative() {
    let mut result = Foo::new(0.000976562, -3.0 * 0.0625).unwrap();
    assert_eq!(result.voltage(), 0.000976562);
    assert_eq!(result.current(), -3.0 * 0.0625);

    result.set_voltage_raw_val(12345);
    assert_eq!(result.voltage_raw_val(), 12345);

    result.set_voltage(63.9990234375).unwrap();
    assert_eq!(result.voltage_raw_val(), 65535);
}

#[test]
fn pack_unpack_message2() {
    let mut result = Amet::new(1, 0.39, 3, 3, true).unwrap();
    assert_eq!(result.one_raw_val(), 1);
    assert_eq!(result.two(), 0.39);
    assert_eq!(result.two_raw_val(), 1);
    assert_eq!(result.three_raw_val(), 3);
    assert_eq!(result.four_raw_val(), 3);
    assert!(result.five());
    assert_eq!(result.five_raw_val(), 1);

    result.set_two_raw_val(200);
    assert_eq!(result.two_raw_val(), 200);
    assert_eq!(result.two(), 78.0);

    result.set_five_raw_val(0);
    assert!(!result.five());
    result.set_five_raw_val(1);
    assert!(result.five());
}

#[test]
fn pack_unpack_message_containing_multiplexed_signals() {
    let mut result = MultiplexTest::new(0, 2).unwrap();
    let mut m0 = MultiplexTestMultiplexorM0::new();
    m0.set_multiplexed_signal_zero_a(1.2).unwrap();
    m0.set_multiplexed_signal_zero_b(2.0).unwrap();
    result.set_m0(m0).unwrap();

    assert_eq!(result.unmultiplexed_signal(), 2);
    assert_eq!(result.multiplexor_raw_val(), 0);
    let multiplexor = result.multiplexor_multiplexed().unwrap();
    if let MultiplexTestMultiplexorIndex::M0(m0) = multiplexor {
        assert_eq!(m0.multiplexed_signal_zero_a(), 1.2);
        assert_eq!(m0.multiplexed_signal_zero_b(), 2.0);
    } else {
        panic!("Invalid multiplexor value");
    }
}

#[test]
fn pack_unpack_signed_truncated_signal() {
    let result = TruncatedBeSignal::new(42).unwrap();
    assert_eq!(result.foo_raw_val(), 42);

    let result = TruncatedLeSignal::new(42).unwrap();
    assert_eq!(result.foo_raw_val(), 42);
}

#[test]
fn pack_unpack_signed_truncated_signal_negative() {
    let result = TruncatedBeSignal::new(-42).unwrap();
    assert_eq!(result.foo_raw_val(), -42);

    let result = TruncatedLeSignal::new(-42).unwrap();
    assert_eq!(result.foo_raw_val(), -42);
}

#[test]
fn offset_integers() {
    let mut m = LargerIntsWithOffsets::new(100, 30000).unwrap();

    // Check min/max limits
    assert_eq!(LargerIntsWithOffsets::TWELVE_MIN, -1000);
    assert_eq!(LargerIntsWithOffsets::TWELVE_MAX, 3000);
    assert_eq!(LargerIntsWithOffsets::SIXTEEN_MIN, -1000);
    assert_eq!(LargerIntsWithOffsets::SIXTEEN_MAX, 64535);

    // Setting at the min/max limits
    m.set_twelve(-1000).unwrap();
    m.set_sixteen(64535).unwrap();
    assert_eq!(m.raw(), b"\x00\xf0\xff\x0f\x00\x00\x00\x00");
    assert_eq!(m.twelve(), -1000);
    assert_eq!(m.sixteen(), 64535);

    m.set_twelve(3000).unwrap();
    m.set_sixteen(-1000).unwrap();
    assert_eq!(m.raw(), b"\xa0\x0f\x00\x00\x00\x00\x00\x00");
    assert_eq!(m.twelve(), 3000);
    assert_eq!(m.sixteen(), -1000);

    // Setting out of range values
    assert_eq!(
        m.set_twelve(-2000),
        Err(CanError::ParameterOutOfRange {
            message_id: Id::Standard(StandardId::new(1338).unwrap())
        })
    );
    assert_eq!(
        m.set_sixteen(65536),
        Err(CanError::ParameterOutOfRange {
            message_id: Id::Standard(StandardId::new(1338).unwrap())
        })
    );
}

#[test]
fn debug_impl() {
    let result = Bar::new(1, 2.0, BarThree::Onest, BarFour::Onest, BarType::X1on).unwrap();
    let dbg = format!("{result:?}");
    assert_eq!(&dbg, "Bar([5, 94, 0, 64, 0, 0, 0, 0])");
}

#[test]
fn debug_alternative_impl() {
    let result = Bar::new(1, 2.0, BarThree::Onest, BarFour::Onest, BarType::X1on).unwrap();
    let dbg = format!("{result:#?}");
    assert_eq!(
        &dbg,
        "Bar {\n    one: 1,\n    two: 1.9499999,\n    three: Onest,\n    four: Onest,\n    xtype: X1on,\n}"
    );
}

#[test]
fn from_enum_into_raw() {
    let raw: u8 = BarThree::Onest.into();
    assert_eq!(raw, 3);
}

#[test]
fn enum_setters_and_getters_are_symmetrical() {
    let mut bar = Bar::new(1, 2.0, BarThree::Onest, BarFour::Onest, BarType::X1on).unwrap();

    // The setter accepts the enum directly.
    bar.set_three(BarThree::Oner).unwrap();
    assert_eq!(bar.three(), BarThree::Oner);

    // Raw / undescribed values remain settable via the `_Other` variant.
    bar.set_three(BarThree::_Other(3)).unwrap();
    assert_eq!(bar.three(), BarThree::Onest);

    // Out-of-range raw values still produce an error.
    assert_eq!(
        bar.set_three(BarThree::_Other(8)),
        Err(CanError::ParameterOutOfRange {
            message_id: Id::Standard(StandardId::new(512).unwrap())
        })
    );
}

#[test]
fn negative_factor() {
    assert_eq!(
        NegativeFactorTest::UNSIGNED_NEGATIVE_FACTOR_SIGNAL_MIN,
        -65535_i32,
        "Rust type should expand to i32 to hold the negated u16"
    );
}

#[test]
fn scaled_signed_enum_matches_raw_values() {
    let state = |raw: u8| {
        ScaledSignals::try_from([raw, 0].as_slice())
            .unwrap()
            .state()
    };
    assert_eq!(state(0xff), ScaledSignalsState::Invalid);
    assert_eq!(state(1), ScaledSignalsState::On);
    assert_eq!(state(0xfd), ScaledSignalsState::_Other(-1.5));
}

#[test]
fn negative_factor_setter_overflow_is_an_error() {
    let mut m = ScaledSignals::try_from([0, 0].as_slice()).unwrap();
    m.set_negated(-255).unwrap();
    assert_eq!(m.negated(), -255);
    // `i16::MIN / -1` does not fit into `i16`
    assert_eq!(
        m.set_negated(i16::MIN),
        Err(CanError::ParameterOutOfRange {
            message_id: ScaledSignals::MESSAGE_ID
        })
    );
    assert_eq!(m.negated(), -255);
}

#[test]
fn setters_reject_values_not_fitting_the_signal() {
    let err = Err(CanError::ParameterOutOfRange {
        message_id: RangesWiderThanSignals::MESSAGE_ID,
    });
    let mut m = RangesWiderThanSignals::try_from([0; 16].as_slice()).unwrap();

    m.set_plain(4095).unwrap();
    assert_eq!(m.set_plain(4096), err);
    assert_eq!(m.plain(), 4095);

    m.set_negated(-255).unwrap();
    assert_eq!(m.set_negated(-256), err);
    assert_eq!(m.negated(), -255);

    m.set_half(-1024.0).unwrap();
    assert_eq!(m.half(), -1024.0);
    // Rounded towards zero
    m.set_half(1023.9).unwrap();
    assert_eq!(m.set_half(1024.0), err);
    assert_eq!(m.set_half(-1024.5), err);
    assert_eq!(m.set_half(f32::NAN), err);
    assert_eq!(m.half(), 1023.5);

    // The maximum is not exactly representable as `f32`, and must not wrap around
    m.set_tenth(RangesWiderThanSignals::TENTH_MAX).unwrap();
    assert_eq!(m.tenth_raw_val(), (1 << 28) - 1);

    // The raw maximum of 255 does not fit into the `i8` physical type
    m.set_mirrored(0).unwrap();
    assert_eq!(m.mirrored_raw_val(), 127);
}

#[test]
fn test_min_max_doesnt_confuse_width() {
    assert_eq!(
        NegativeFactorTest::WIDTH_MORE_THAN_MIN_MAX_MAX,
        2_i16,
        "This signal should be i16 even though the min/max only needs i8."
    );
}

#[test]
fn test_standard_id() {
    assert_eq!(
        Foo::MESSAGE_ID,
        Id::Standard(StandardId::new(0x100).unwrap())
    );
}

#[test]
fn test_extended_id() {
    assert_eq!(
        MsgExtendedId::MESSAGE_ID,
        Id::Extended(ExtendedId::new(0x1234).unwrap())
    );
}

#[test]
fn test_message_size() {
    assert_eq!(Foo::MESSAGE_SIZE, 4);
    assert_eq!(MsgExtendedId::MESSAGE_SIZE, 8);

    let m = Foo::new(0.0, 0.0).unwrap();
    assert_eq!(m.raw().len(), Foo::MESSAGE_SIZE);
}
