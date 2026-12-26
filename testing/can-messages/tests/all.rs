#![expect(clippy::excessive_precision, clippy::unreadable_literal)]

#[cfg(feature = "arb")]
use arbitrary::{Arbitrary as _, Unstructured};
#[cfg(feature = "arb")]
use can_messages::WideFloats;
use can_messages::{
    Amet, Bar, BarFour, BarThree, BarType, CanError, Foo, IeeeFloats, InexactFactors, LargeOffsets,
    LargerIntsWithOffsets, MsgExtendedId, MultiplexTest, MultiplexTestMultiplexorIndex,
    MultiplexTestMultiplexorM0, NarrowPhysicalTypes, NegativeFactorTest, RangesWiderThanSignals,
    RoundedLimits, ScaledSignals, ScaledSignalsState, TruncatedBeSignal, TruncatedLeSignal,
    UnspecifiedLimits,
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
fn setting_multiplexed_signals_twice_keeps_their_value() {
    let mut result = MultiplexTest::new(0, 2).unwrap();
    for _ in 0..2 {
        let mut m0 = MultiplexTestMultiplexorM0::new();
        m0.set_multiplexed_signal_zero_a(1.2).unwrap();
        result.set_m0(m0).unwrap();
    }
    assert_eq!(result.raw(), &[0x20, 0xc0, 0, 0, 0, 0, 0, 0]);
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
    // Rounding up would not fit
    m.set_half(1023.9).unwrap();
    assert_eq!(m.set_half(1024.0), err);
    assert_eq!(m.set_half(-1024.5), err);
    assert_eq!(m.set_half(f32::NAN), err);
    assert_eq!(m.half(), 1023.5);

    // The maximum must not wrap around
    m.set_tenth(RangesWiderThanSignals::TENTH_MAX).unwrap();
    assert_eq!(m.tenth_raw_val(), (1 << 28) - 1);

    // The raw maximum of 255 does not fit into the `i8` physical type
    m.set_mirrored(0).unwrap();
    assert_eq!(m.mirrored_raw_val(), 127);
}

/// The physical types `i8` and `i16` cannot hold all raw or scaled values without the offset.
#[test]
fn scaling_does_not_overflow_the_physical_type() {
    let mut m = NarrowPhysicalTypes::try_from([0; 3].as_slice()).unwrap();
    for raw in 0..=u8::MAX {
        let (mirrored, centered) = (127 - i16::from(raw), i16::from(raw) - 128);
        let steep = i32::from(raw) * 200 - 30000;
        m.set_mirrored(mirrored.try_into().unwrap()).unwrap();
        m.set_centered(centered.try_into().unwrap()).unwrap();
        m.set_steep(steep.try_into().unwrap()).unwrap();
        assert_eq!(m.raw(), &[raw; 3]);
        assert_eq!(i16::from(m.mirrored()), mirrored);
        assert_eq!(i16::from(m.centered()), centered);
        assert_eq!(i32::from(m.steep()), steep);
    }
}

#[test]
fn large_offsets() {
    let mut m = LargeOffsets::try_from([0; 6].as_slice()).unwrap();
    for raw in 0..=u8::MAX {
        // `f32` cannot represent all of these values
        let half = 16_777_216.0 + f64::from(raw) * 0.5;
        m.set_half(half).unwrap();
        assert_eq!((m.half(), m.half_raw_val()), (half, raw));

        let wide = (1 << 64) + u128::from(raw);
        m.set_wide(wide).unwrap();
        assert_eq!((m.wide(), m.wide_raw_val()), (wide, raw));
    }
    for raw in [i32::MIN, -1, 0, 1, i32::MAX] {
        let wide = (1 << 63) - 4_294_967_297 * i128::from(raw);
        let wide = u128::try_from(wide).unwrap();
        m.set_wide_negated(wide).unwrap();
        assert_eq!((m.wide_negated(), m.wide_negated_raw_val()), (wide, raw));
    }
}

/// Factors like 0.001 have no exact float representation, so values must be rounded to the raw one.
#[test]
fn scaled_values_are_rounded_to_the_nearest_raw_value() {
    let mut m = InexactFactors::try_from([0; 8].as_slice()).unwrap();
    for raw in 0..=u16::MAX {
        let decimal = format!("{}.{:03}", raw / 1000, raw % 1000);
        m.set_milli(decimal.parse().unwrap()).unwrap();
        assert_eq!(m.milli_raw_val(), raw);
        m.set_milli(m.milli()).unwrap();
        assert_eq!(m.milli_raw_val(), raw);
    }
    for raw in -(1 << 19)..(1 << 19) {
        m.set_tenth_raw_val(raw);
        m.set_tenth(m.tenth()).unwrap();
        assert_eq!(m.tenth_raw_val(), raw);
    }
    for raw in (-(1 << 27)..(1 << 27)).step_by(1009) {
        let degrees: f64 = format!("{raw}e-7").parse().unwrap();
        m.set_degrees(degrees).unwrap();
        assert_eq!(m.degrees_raw_val(), raw);
        m.set_degrees(m.degrees()).unwrap();
        assert_eq!(m.degrees_raw_val(), raw);
    }

    m.set_milli(0.0014).unwrap();
    assert_eq!(m.milli_raw_val(), 1);
    m.set_milli(0.0016).unwrap();
    assert_eq!(m.milli_raw_val(), 2);
    m.set_tenth(-3.86).unwrap();
    assert_eq!(m.tenth_raw_val(), -2);
}

#[test]
fn ieee_floats() {
    let mut m = IeeeFloats::new(1.5, -0.1, 11.0).unwrap();
    assert_eq!((m.single(), m.double(), m.scaled()), (1.5, -0.1, 11.0));
    assert_eq!(m.single_raw_val(), 1.5_f32.to_bits().cast_signed());
    assert_eq!(m.raw()[8..16], (-0.1_f64).to_be_bytes());
    assert_eq!(m.raw()[16..20], 2.0_f32.to_le_bytes());

    // Without limits, all values are valid
    m.set_single(f32::NAN).unwrap();
    assert!(m.single().is_nan());
    m.set_double(f64::MAX).unwrap();
    assert_eq!(m.double(), f64::MAX);
    assert_eq!(IeeeFloats::DOUBLE_MIN, f64::MIN);

    assert_eq!(IeeeFloats::SCALED_MAX, 100.0);
    for value in [100.5, f32::NAN] {
        assert_eq!(
            m.set_scaled(value),
            Err(CanError::ParameterOutOfRange {
                message_id: IeeeFloats::MESSAGE_ID
            })
        );
    }
    assert_eq!(m.scaled(), 11.0);
}

/// Only values that fit into the signals are generated, even if the DBC ranges are wider.
#[test]
#[cfg(feature = "arb")]
fn arbitrary_values_fit_into_signals() {
    for byte in 0..=u8::MAX {
        let bytes = [byte; 64];
        RangesWiderThanSignals::arbitrary(&mut Unstructured::new(&bytes)).unwrap();
        IeeeFloats::arbitrary(&mut Unstructured::new(&bytes)).unwrap();
        WideFloats::arbitrary(&mut Unstructured::new(&bytes)).unwrap();
    }
}

/// The limits in the DBC file are rounded to values that are out of range for the type.
#[test]
fn rounded_limits_are_clamped_to_the_type() {
    assert_eq!(RoundedLimits::WIDE_MAX, u64::MAX);
    assert_eq!(RoundedLimits::WIDE_SIGNED_MIN, i64::MIN);
    let m = RoundedLimits::new(u64::MAX, i64::MIN).unwrap();
    assert_eq!((m.wide(), m.wide_signed()), (u64::MAX, i64::MIN));
}

/// `[0|0]` means that there are no limits, so all values that fit into the signal are valid.
#[test]
fn unspecified_limits_only_reject_values_not_fitting_the_signal() {
    let err = Err(CanError::ParameterOutOfRange {
        message_id: UnspecifiedLimits::MESSAGE_ID,
    });
    let mut m = UnspecifiedLimits::new(1, -2048, 500, -64.0).unwrap();
    assert_eq!(m.raw(), &[0x01, 0x80, 0xff, 0x80, 0, 0, 0, 0]);
    assert_eq!((m.twelve(), m.scaled(), m.half()), (-2048, 500, -64.0));

    assert_eq!(m.set_twelve(2048), err);
    assert_eq!(m.set_scaled(-12), err);
    assert_eq!(m.set_half(64.0), err);

    assert_eq!(UnspecifiedLimits::TWELVE_MIN, -2048);
    assert_eq!(UnspecifiedLimits::SCALED_MAX, 500);
    assert_eq!(UnspecifiedLimits::HALF_MAX, 63.5);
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
