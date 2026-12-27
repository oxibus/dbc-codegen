#![expect(clippy::excessive_precision, clippy::unreadable_literal)]

#[cfg(feature = "arb")]
use arbitrary::{Arbitrary as _, Unstructured};
#[cfg(feature = "arb")]
use can_messages::WideFloats;
use can_messages::padding::{Padded, PaddedSelectorM0, PaddedSelectorM1};
use can_messages::{
    Amet, Bar, BarFour, BarThree, BarType, BigEndianMultiplexor, BigEndianMultiplexorMuxM291,
    BoolMultiplexor, BoolMultiplexorMuxIndex, BoolMultiplexorMuxM1, CanError, ClashingNames, Dolor,
    DolorOneFloat, FloatScaledMultiplexor, FloatScaledMultiplexorMuxM9, Foo, Halves, IeeeFloats,
    InexactFactors, InexactLimits, IntScaledMultiplexor, IntScaledMultiplexorMuxM1, LargeOffsets,
    LargerIntsWithOffsets, Messages, MsgExtendedId, MultiplexTest, MultiplexTestMultiplexorIndex,
    MultiplexTestMultiplexorM0, MultiplexedBigEndian, MultiplexedBigEndianSelectorM0,
    MultiplexedBigEndianSelectorM1, MultiplexedCanFd, MultiplexedCanFdSelectorM1, MultiplexedEnum,
    MultiplexedEnumLevel, MultiplexedEnumMuxIndex, MultiplexedEnumMuxM1, MultiplexedLayouts,
    MultiplexedLayoutsSelectorM0, MultiplexedLayoutsSelectorM1, MultiplexedLayoutsSelectorM2,
    MultiplexedRanges, MultiplexedRangesSelectorIndex, MultiplexedRangesSelectorM3, NameClash,
    NameClash2, NameClashState, NameClashState2, NarrowPhysicalTypes, NegativeFactorTest,
    NumberClash, NumberClash2, NumberClash3, NumberClashValue2, NumberClashValue3, Option2,
    PhysValClash, PhysValClashState, RangesClashSelectorM1, RangesClashSelectorM3,
    RangesWiderThanSignals, RepeatedClash, RepeatedClashRaw2, RepeatedEnumFlag,
    RepeatedEnumSelectorM0, RepeatedEnumSelectorM1, RepeatedInverted, RepeatedInvertedValue,
    Result2, RoundedLimits, ScaledBits, ScaledEnums, ScaledEnumsBits, ScaledEnumsDouble,
    ScaledEnumsHalf, ScaledEnumsShifted, ScaledEnumsSigned, ScaledEnumsTenth, ScaledFloats,
    ScaledIntegers, ScaledSignals, ScaledSignalsState, SignedMultiplexor, SignedMultiplexorMuxM7,
    SingleBits, SingleBitsInvertedEnum, SingleBitsSignedEnum, TruncatedBeSignal, TruncatedLeSignal,
    UnspecifiedLimits, UnusualEnums, UnusualEnumsBit, UnusualEnumsInverted, UnusualEnumsNegated,
    UnusualEnumsUndescribed, UnusualEnumsWide, WideMultiplexor, X4multiplexedNameClash,
    X4multiplexedNameClashSelectorM0, X4multiplexedNameClashSelectorM1, XSelf, XSelfLevel,
    no_signals,
};
use embedded_can::{ExtendedId, Frame as _, Id, StandardId};

#[test]
fn check_range_value_error() {
    let result = Bar::new(1, 2.0, BarThree::Onest, BarFour::Other(4), BarType::X1on);
    assert_eq!(
        result.unwrap_err(),
        CanError::ParameterOutOfRange {
            message_id: Id::Standard(StandardId::new(512).unwrap()),
            signal: Some("Four"),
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
fn messages_and_multiplexed_types_are_copy() {
    fn assert_copy<T: Copy>() {}
    assert_copy::<Messages>();
    assert_copy::<MultiplexTest>();
    assert_copy::<MultiplexTestMultiplexorIndex>();
    assert_copy::<MultiplexTestMultiplexorM0>();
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

/// Multiplexor indexes are raw values, so neither the scaling nor the DBC range applies to them.
#[test]
fn multiplexor_indexes_are_raw_values() {
    let mut m = BoolMultiplexor::new(false).unwrap();
    let mut b = BoolMultiplexorMuxM1::new();
    b.set_b(7).unwrap();
    m.set_m1(b).unwrap();
    assert_eq!(m.raw(), &[1, 7]);
    let BoolMultiplexorMuxIndex::M1(b) = m.mux_multiplexed().unwrap() else {
        panic!("Invalid multiplexor value");
    };
    assert_eq!(b.b(), 7);

    let mut m = IntScaledMultiplexor::new(0).unwrap();
    m.set_m1(IntScaledMultiplexorMuxM1::new()).unwrap();
    assert_eq!((m.mux_raw_val(), m.raw()), (1, &[1, 0]));
    let m = IntScaledMultiplexor::new(4).unwrap();
    assert_eq!(
        m.mux_multiplexed().err(),
        Some(CanError::InvalidMultiplexor {
            message_id: IntScaledMultiplexor::MESSAGE_ID,
            multiplexor: 2,
        })
    );

    let mut m = FloatScaledMultiplexor::try_from([0, 0].as_slice()).unwrap();
    m.set_m9(FloatScaledMultiplexorMuxM9::new()).unwrap();
    assert_eq!(m.raw(), &[9, 0]);
}

#[test]
fn multiplexor_layouts() {
    let mut m = BigEndianMultiplexor::try_from([0, 0x0f, 0].as_slice()).unwrap();
    let mut a = BigEndianMultiplexorMuxM291::new();
    a.set_a(7).unwrap();
    m.set_m291(a).unwrap();
    assert_eq!((m.mux_raw_val(), m.raw()), (0x123, &[0x12, 0x3f, 7]));
    assert!(m.mux_multiplexed().is_ok());
    let m = BigEndianMultiplexor::new(4095).unwrap();
    assert_eq!(
        m.mux_multiplexed().err(),
        Some(CanError::InvalidMultiplexor {
            message_id: BigEndianMultiplexor::MESSAGE_ID,
            multiplexor: 4095,
        })
    );

    let mut m = SignedMultiplexor::new(0).unwrap();
    m.set_m7(SignedMultiplexorMuxM7::new()).unwrap();
    assert_eq!((m.mux_raw_val(), m.raw()), (7, &[7, 0]));
    assert!(m.mux_multiplexed().is_ok());
    let m = SignedMultiplexor::new(-1).unwrap();
    assert_eq!(
        m.mux_multiplexed().err(),
        Some(CanError::InvalidMultiplexor {
            message_id: SignedMultiplexor::MESSAGE_ID,
            multiplexor: -1,
        })
    );

    let m = WideMultiplexor::new(u32::MAX).unwrap();
    assert_eq!(
        m.mux_multiplexed().err(),
        Some(CanError::InvalidMultiplexor {
            message_id: WideMultiplexor::MESSAGE_ID,
            multiplexor: u32::MAX.into(),
        })
    );
}

/// Signals with the names of variables and trait methods that the generated code uses.
#[test]
fn signal_names_do_not_clash() {
    let m = ClashingNames::new(1, 2, 3).unwrap();
    assert_eq!((m.res(), m.u(), m.id()), (1, 2, 3));
    assert!(!m.is_extended());
    #[cfg(feature = "arb")]
    ClashingNames::arbitrary(&mut Unstructured::new(&[3, 4, 5])).unwrap();
}

/// `Flag` is also listed for the value of `FLAG`.
#[test]
fn clashing_names_of_several_multiplexor_values_are_unique() {
    let mut m1 = RangesClashSelectorM1::new();
    m1.set_flag(true).unwrap();
    assert!(m1.flag());
    let mut m3 = RangesClashSelectorM3::new();
    m3.set_flag_2(true).unwrap();
    assert_eq!((m3.flag(), m3.flag_2()), (false, true));
}

/// `Shared` is listed for the values 1, 3 and 4.
#[test]
fn signal_multiplexed_by_several_values() {
    let mut m3 = MultiplexedRangesSelectorM3::new();
    m3.set_shared(7).unwrap();
    let mut m = MultiplexedRanges::new(0).unwrap();
    m.set_m3(m3).unwrap();
    assert_eq!(m.raw(), &[3, 7, 0]);

    let shared = |raw: [u8; 3]| {
        let m = MultiplexedRanges::try_from(raw.as_slice()).unwrap();
        match m.selector_multiplexed()? {
            MultiplexedRangesSelectorIndex::M1(v) => Ok((v.shared(), None)),
            MultiplexedRangesSelectorIndex::M3(v) => Ok((v.shared(), None)),
            MultiplexedRangesSelectorIndex::M4(v) => Ok((v.shared(), Some(v.single()))),
        }
    };
    assert_eq!(shared([1, 8, 9]), Ok((8, None)));
    assert_eq!(shared([3, 8, 9]), Ok((8, None)));
    assert_eq!(shared([4, 8, 9]), Ok((8, Some(9))));
    assert_eq!(
        shared([2, 8, 9]),
        Err(CanError::InvalidMultiplexor {
            message_id: MultiplexedRanges::MESSAGE_ID,
            multiplexor: 2
        })
    );
}

#[test]
fn setting_multiplexed_signals_replaces_previous_ones() {
    let m0 = |value| {
        let mut m0 = MultiplexedLayoutsSelectorM0::default();
        m0.set_short(value).unwrap();
        m0
    };
    let mut m1 = MultiplexedLayoutsSelectorM1::new();
    m1.set_long(0xffff).unwrap();
    let mut m2 = MultiplexedLayoutsSelectorM2::new();
    m2.set_overlaps_always(0xaa).unwrap();

    let mut m = MultiplexedLayouts::new(0, 0x11).unwrap();
    m.set_m0(m0(0x0f)).unwrap();
    assert_eq!(m.raw(), &[0x10, 0xf1, 0x00, 0]);
    m.set_m0(m0(0xf0)).unwrap();
    assert_eq!(m.raw(), &[0x10, 0x01, 0x0f, 0]);

    m.set_m1(m1).unwrap();
    assert_eq!(m.raw(), &[0x11, 0xf1, 0xff, 0x0f]);
    // Also resets the bits that only `m1` uses
    m.set_m0(m0(0x0f)).unwrap();
    assert_eq!(m.raw(), &[0x10, 0xf1, 0x00, 0]);
    assert_eq!(m.always(), 0x11);

    m.set_m2(m2).unwrap();
    assert_eq!(m.raw(), &[0x12, 0xaa, 0x00, 0]);
}

#[test]
fn setting_big_endian_multiplexed_signals_replaces_previous_ones() {
    let mut m0 = MultiplexedBigEndianSelectorM0::new();
    m0.set_short(0x5).unwrap();
    let mut m1 = MultiplexedBigEndianSelectorM1::new();
    m1.set_long(0xfff).unwrap();

    let mut m = MultiplexedBigEndian::new(0, 0xa).unwrap();
    m.set_m1(m1).unwrap();
    assert_eq!(m.raw(), &[0x1a, 0xff, 0xf0]);
    m.set_m0(m0).unwrap();
    assert_eq!(m.raw(), &[0x0a, 0x50, 0x00]);
}

/// The standard library only implements `Default` for arrays of up to 32 items.
#[test]
fn multiplexed_types_of_long_messages_have_a_default() {
    let mut m1 = MultiplexedCanFdSelectorM1::default();
    m1.set_last(0xff).unwrap();
    let mut m = MultiplexedCanFd::new(0).unwrap();
    m.set_m1(m1).unwrap();
    assert_eq!((m.raw()[0], m.raw()[63]), (1, 0xff));
}

/// `serde` only implements its traits for arrays of up to 32 items.
#[test]
#[cfg(feature = "serde")]
fn long_messages_can_be_serialized() {
    let mut m1 = MultiplexedCanFdSelectorM1::new();
    m1.set_last(0x12).unwrap();
    let mut m = MultiplexedCanFd::new(0).unwrap();
    m.set_m1(m1).unwrap();

    let json = serde_json::to_string(&m1).unwrap();
    let m1: MultiplexedCanFdSelectorM1 = serde_json::from_str(&json).unwrap();
    assert_eq!(m1.last(), 0x12);

    let json = serde_json::to_string(&m).unwrap();
    let restored: MultiplexedCanFd = serde_json::from_str(&json).unwrap();
    assert_eq!(restored.raw(), m.raw());
}

/// Bits without a signal for the current multiplexor value are padded with ones.
#[test]
fn multiplexed_signals_are_padded() {
    let mut m0 = PaddedSelectorM0::default();
    m0.set_short(0x5).unwrap();
    let mut m1 = PaddedSelectorM1::new();
    m1.set_long(0x123).unwrap();

    let mut m = Padded::new(0, 0xa).unwrap();
    assert_eq!(m.raw(), &[0xa0, 0xff, 0xff, 0xff]);
    m.set_m1(m1).unwrap();
    assert_eq!(m.raw(), &[0xa1, 0x23, 0xf1, 0xff]);
    m.set_m0(m0).unwrap();
    assert_eq!(m.raw(), &[0xa0, 0xf5, 0xff, 0xff]);
}

#[test]
fn changing_a_multiplexed_signal_keeps_the_others() {
    let mut m0 = MultiplexTestMultiplexorM0::new();
    m0.set_multiplexed_signal_zero_a(1.2).unwrap();
    m0.set_multiplexed_signal_zero_b(2.5).unwrap();
    let mut m = MultiplexTest::new(0, 2).unwrap();
    m.set_m0(m0).unwrap();

    let Ok(MultiplexTestMultiplexorIndex::M0(mut m0)) = m.multiplexor_multiplexed() else {
        panic!("wrong multiplexor");
    };
    m0.set_multiplexed_signal_zero_a(0.5).unwrap();
    m.set_m0(m0).unwrap();

    let Ok(MultiplexTestMultiplexorIndex::M0(m0)) = m.multiplexor_multiplexed() else {
        panic!("wrong multiplexor");
    };
    assert_eq!(m0.multiplexed_signal_zero_a(), 0.5);
    assert_eq!(m0.multiplexed_signal_zero_b(), 2.5);
    assert_eq!(m.unmultiplexed_signal(), 2);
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
            message_id: Id::Standard(StandardId::new(1338).unwrap()),
            signal: Some("Twelve"),
        })
    );
    assert_eq!(
        m.set_sixteen(65536),
        Err(CanError::ParameterOutOfRange {
            message_id: Id::Standard(StandardId::new(1338).unwrap()),
            signal: Some("Sixteen"),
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

    // Raw / undescribed values remain settable via the `Other` variant.
    bar.set_three(BarThree::Other(3)).unwrap();
    assert_eq!(bar.three(), BarThree::Onest);

    // Out-of-range raw values still produce an error.
    assert_eq!(
        bar.set_three(BarThree::Other(8)),
        Err(CanError::ParameterOutOfRange {
            message_id: Id::Standard(StandardId::new(512).unwrap()),
            signal: Some("Three"),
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
    assert_eq!(state(0xfd), ScaledSignalsState::Other(-1.5));
}

/// Value descriptions list raw values, so neither the scaling nor the DBC range applies to them.
#[test]
fn described_values_are_symmetrical() {
    use ScaledEnumsBits as Bits;
    use ScaledEnumsDouble as Double;
    use ScaledEnumsHalf as Half;
    use ScaledEnumsShifted as Shifted;
    use ScaledEnumsSigned as Signed;
    use ScaledEnumsTenth as Tenth;
    let mut m = ScaledEnums::try_from([0; 5].as_slice()).unwrap();

    for (value, raw, physical) in [
        (Half::Off, 0, 0.0),
        (Half::On, 2, 1.0),
        (Half::Max, 4, 2.0),
        (Half::Invalid, 255, 127.5),
        (Half::Other(1.5), 3, 1.5),
    ] {
        m.set_half(value).unwrap();
        assert_eq!((m.half(), m.half_raw_val()), (value, raw));
        assert_eq!(f32::from(value), physical);
    }

    // The physical value of 3 is inexact
    for (value, raw, physical) in [
        (Tenth::Reserved(3), 3, -4.7),
        (Tenth::Reserved(7), 7, -4.3),
        (Tenth::On, 8, -4.2),
    ] {
        m.set_tenth(value).unwrap();
        assert_eq!((m.tenth(), m.tenth_raw_val()), (value, raw));
        assert_eq!(f32::from(value), physical);
    }

    for (value, raw, physical) in [
        (Double::Off, 0, 10),
        (Double::On, 1, 12),
        (Double::Reserved(254), 254, 518),
        (Double::Reserved(255), 255, 520),
        (Double::Other(14), 2, 14),
    ] {
        m.set_double(value).unwrap();
        assert_eq!((m.double(), m.double_raw_val()), (value, raw));
        assert_eq!(u16::from(value), physical);
    }

    for (value, raw, physical) in [
        (Shifted::Off, 0, -3),
        (Shifted::On, 1, -2),
        (Shifted::Invalid, 63, 60),
        (Shifted::Other(0), 3, 0),
    ] {
        m.set_shifted(value).unwrap();
        assert_eq!((m.shifted(), m.shifted_raw_val()), (value, raw));
        assert_eq!(i8::from(value), physical);
    }

    // The file lists the bits of negative values as if the signal was unsigned
    for (value, raw) in [
        (Signed::Low, -2),
        (Signed::On, 1),
        (Signed::Invalid, -1),
        (Signed::Other(-100), -100),
    ] {
        m.set_signed(value).unwrap();
        assert_eq!((m.signed(), m.signed_raw_val()), (value, raw));
        assert_eq!(i8::from(value), raw);
    }

    // The opposite: a negative value of an unsigned signal
    for (value, raw) in [(Bits::Invalid, 3), (Bits::On, 2), (Bits::Other(1), 1)] {
        m.set_bits(value).unwrap();
        assert_eq!((m.bits(), m.bits_raw_val()), (value, raw));
        assert_eq!(u8::from(value), raw);
    }
}

#[test]
fn names_that_are_not_valid_in_rust() {
    use XSelfLevel as Level;
    let mut m = XSelf::new(1, 2, Level::Minus5v).unwrap();
    assert_eq!((m.xgen(), m.xtype(), m.level_raw_val()), (1, 2, 1));
    for (value, raw) in [
        (Level::Plus5v(0), 0),
        (Level::Minus5v, 1),
        (Level::Plus5v(2), 2),
        (Level::MS, 3),
        (Level::NotUsed(4), 4),
        (Level::NotUsed(5), 5),
        (Level::XOther, 6),
        (Level::X, 7),
        (Level::Mode, 8),
        // `Mode2` is the name of the next description
        (Level::Mode3, 9),
        (Level::Mode2, 10),
        (Level::Ab, 11),
        (Level::AB, 12),
        (Level::Other(13), 13),
    ] {
        m.set_level(value).unwrap();
        assert_eq!((m.level(), m.level_raw_val()), (value, raw));
    }
}

#[test]
fn unusual_enums_are_symmetrical() {
    use UnusualEnumsBit as Bit;
    use UnusualEnumsInverted as Inverted;
    use UnusualEnumsNegated as Negated;
    use UnusualEnumsUndescribed as Undescribed;
    use UnusualEnumsWide as Wide;
    let mut m = UnusualEnums::try_from([0; 10].as_slice()).unwrap();

    for raw in [0, 1] {
        m.set_bit(Bit::Any(raw)).unwrap();
        m.set_inverted(Inverted::Any(raw)).unwrap();
        assert_eq!((m.bit(), m.inverted()), (Bit::Any(raw), Inverted::Any(raw)));
        assert_eq!((m.bit_raw_val(), m.inverted_raw_val()), (raw, raw));
        assert_eq!(bool::from(m.bit()), raw == 1);
        assert_eq!(bool::from(m.inverted()), raw == 0);
    }

    // None of the descriptions fit, so there are no variants for them
    m.set_undescribed(Undescribed::Other(3)).unwrap();
    let Undescribed::Other(value) = m.undescribed();
    assert_eq!(value, 3);

    for (value, raw, physical) in [
        (Negated::Off, 0, 0),
        (Negated::Invalid, 255, -255),
        (Negated::Other(-7), 7, -7),
    ] {
        m.set_negated(value).unwrap();
        assert_eq!((m.negated(), m.negated_raw_val()), (value, raw));
        assert_eq!(i16::from(value), physical);
    }

    for (value, raw) in [(Wide::Min, i64::MIN), (Wide::Invalid, -1)] {
        m.set_wide(value).unwrap();
        assert_eq!((m.wide(), m.wide_raw_val()), (value, raw));
        assert_eq!(i64::from(value), raw);
    }
}

#[test]
fn multiplexed_enum() {
    use MultiplexedEnumLevel as Level;
    for (value, raw) in [
        (Level::On, 2),
        (Level::Invalid, 255),
        (Level::Other(1.5), 3),
    ] {
        let mut m1 = MultiplexedEnumMuxM1::new();
        m1.set_level(value).unwrap();
        let mut m = MultiplexedEnum::new(0).unwrap();
        m.set_m1(m1).unwrap();
        assert_eq!(m.raw(), &[1, raw]);
        let MultiplexedEnumMuxIndex::M1(m1) = m.mux_multiplexed().unwrap();
        assert_eq!(m1.level(), value);
    }
}

#[test]
fn value_described_as_other() {
    let mut m = Dolor::new(DolorOneFloat::XOther).unwrap();
    assert_eq!(
        (m.one_float(), m.one_float_raw_val()),
        (DolorOneFloat::XOther, 5)
    );
    m.set_one_float(DolorOneFloat::Other(2.0)).unwrap();
    assert_eq!(
        (m.one_float(), m.one_float_raw_val()),
        (DolorOneFloat::Other(2.0), 4)
    );
}

/// Setting these would be read back as another variant.
#[test]
fn undescribed_values_of_duplicate_descriptions_are_an_error() {
    let err = |signal| {
        Err(CanError::ParameterOutOfRange {
            message_id: ScaledEnums::MESSAGE_ID,
            signal: Some(signal),
        })
    };
    let mut m = ScaledEnums::try_from([9; 5].as_slice()).unwrap();
    assert_eq!(m.set_tenth(ScaledEnumsTenth::Reserved(8)), err("Tenth"));
    assert_eq!(m.set_double(ScaledEnumsDouble::Reserved(2)), err("Double"));
    assert_eq!(m.raw(), &[9; 5]);
}

#[test]
fn single_bits() {
    let mut m = SingleBits::new(
        true,
        SingleBitsInvertedEnum::Active,
        true,
        SingleBitsSignedEnum::On,
        true,
    )
    .unwrap();
    assert_eq!(m.raw(), &[0b1100]);
    assert!(m.signed_inverted_phys_val());
    assert!(m.inverted_phys_val());
    assert!(m.signed_bit());
    assert_eq!(m.signed_bit_raw_val(), -1);
    // Value descriptions list raw values
    assert_eq!(m.inverted_enum(), SingleBitsInvertedEnum::Active);
    assert!(bool::from(m.inverted_enum()));
    assert_eq!(m.signed_enum(), SingleBitsSignedEnum::On);
    assert!(bool::from(m.signed_enum()));

    m.set_inverted_phys_val(false).unwrap();
    m.set_inverted_enum(SingleBitsInvertedEnum::Idle).unwrap();
    m.set_signed_bit(false).unwrap();
    m.set_signed_enum(SingleBitsSignedEnum::Off).unwrap();
    m.set_signed_inverted_phys_val(false).unwrap();
    assert_eq!(m.raw(), &[0b1_0011]);
    assert!(!m.signed_inverted_phys_val());
    assert!(!m.inverted_phys_val());
    assert!(!m.signed_bit());
    assert_eq!(m.inverted_enum(), SingleBitsInvertedEnum::Idle);
    assert_eq!(m.signed_enum(), SingleBitsSignedEnum::Off);
}

/// Only bits with a physical value of 0 or 1 are booleans.
#[test]
fn scaled_bits() {
    let mut m = ScaledBits::new(2, 100, -0.4).unwrap();
    assert_eq!(m.raw(), &[0b111]);
    assert_eq!((m.one_or_two(), m.percent(), m.tenth()), (2, 100, -0.4));

    m.set_one_or_two(1).unwrap();
    m.set_percent(0).unwrap();
    m.set_tenth(-0.5).unwrap();
    assert_eq!(m.raw(), &[0]);
    assert_eq!((m.one_or_two(), m.percent(), m.tenth()), (1, 0, -0.5));

    let err = |signal| {
        Err(CanError::ParameterOutOfRange {
            message_id: ScaledBits::MESSAGE_ID,
            signal: Some(signal),
        })
    };
    assert_eq!(
        (m.set_one_or_two(0), m.set_percent(101)),
        (err("OneOrTwo"), err("Percent"))
    );
}

#[test]
fn enum_physical_values() {
    let mut m = ScaledSignals::try_from([1, 0].as_slice()).unwrap();
    assert_eq!(m.state(), ScaledSignalsState::On);
    assert_eq!(m.state_phys_val(), 0.5);
    m.set_state_phys_val(-1.5).unwrap();
    assert_eq!(m.raw(), &[0xfd, 0]);
    assert_eq!(m.state(), ScaledSignalsState::Other(-1.5));
    assert_eq!(
        m.set_state_phys_val(64.0),
        Err(CanError::ParameterOutOfRange {
            message_id: ScaledSignals::MESSAGE_ID,
            signal: Some("State"),
        })
    );

    let mut m = SingleBits::try_from([0].as_slice()).unwrap();
    assert!(m.inverted_enum_phys_val());
    m.set_inverted_enum_phys_val(false).unwrap();
    assert_eq!(m.inverted_enum(), SingleBitsInvertedEnum::Idle);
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
            message_id: ScaledSignals::MESSAGE_ID,
            signal: Some("Negated"),
        })
    );
    assert_eq!(m.negated(), -255);
}

#[test]
fn setters_reject_values_not_fitting_the_signal() {
    let err = |signal| {
        Err(CanError::ParameterOutOfRange {
            message_id: RangesWiderThanSignals::MESSAGE_ID,
            signal: Some(signal),
        })
    };
    let mut m = RangesWiderThanSignals::try_from([0; 16].as_slice()).unwrap();

    m.set_plain(4095).unwrap();
    assert_eq!(m.set_plain(4096), err("Plain"));
    assert_eq!(m.plain(), 4095);

    m.set_negated(-255).unwrap();
    assert_eq!(m.set_negated(-256), err("Negated"));
    assert_eq!(m.negated(), -255);

    m.set_half(-1024.0).unwrap();
    assert_eq!(m.half(), -1024.0);
    // The nearest raw value must fit
    m.set_half(1023.7).unwrap();
    assert_eq!(m.set_half(1023.75), err("Half"));
    assert_eq!(m.set_half(1024.0), err("Half"));
    assert_eq!(m.set_half(-1024.5), err("Half"));
    assert_eq!(m.set_half(f32::NAN), err("Half"));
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
                message_id: IeeeFloats::MESSAGE_ID,
                signal: Some("Scaled"),
            })
        );
    }
    assert_eq!(m.scaled(), 11.0);
}

/// A finite value never turns into infinity because of the scaling.
#[test]
fn ieee_float_scaling_overflow_is_an_error() {
    let mut m = ScaledFloats::new(1.5).unwrap();
    assert_eq!(m.half_raw_val(), 3.0_f32.to_bits().cast_signed());
    assert_eq!(
        m.set_half(3.0e38),
        Err(CanError::ParameterOutOfRange {
            message_id: ScaledFloats::MESSAGE_ID,
            signal: Some("Half"),
        })
    );
    assert_eq!(m.half(), 1.5);
    m.set_half(f32::INFINITY).unwrap();
    assert_eq!(m.half(), f32::INFINITY);
}

/// The getters return e.g. 62.300003 for the maximum of 62.3.
#[test]
fn setters_accept_the_values_of_getters_at_the_limits() {
    let mut m = InexactLimits::try_from([0; 8].as_slice()).unwrap();
    for raw in [0, 1, 1022, 1023] {
        m.set_tenth_raw_val(raw);
        m.set_tenth(m.tenth()).unwrap();
        m.set_negated_raw_val(raw);
        m.set_negated(m.negated()).unwrap();
        assert_eq!((m.tenth_raw_val(), m.negated_raw_val()), (raw, raw));
    }
    m.set_rounded_raw_val(u16::MAX);
    m.set_rounded(m.rounded()).unwrap();
    assert_eq!(m.rounded_raw_val(), u16::MAX);

    let err = |signal| {
        Err(CanError::ParameterOutOfRange {
            message_id: InexactLimits::MESSAGE_ID,
            signal: Some(signal),
        })
    };
    assert_eq!(m.set_tenth(62.32), err("Tenth"));
    assert_eq!(m.set_negated(-39.98), err("Negated"));
    assert_eq!(m.set_rounded(511.993), err("Rounded"));
    // Limits between two raw values do not include them
    m.set_limited(0.3).unwrap();
    assert_eq!(m.set_limited(0.2), err("Limited"));
}

#[test]
fn scaled_integers_are_rounded_to_the_nearest_raw_value() {
    let err = |signal| {
        Err(CanError::ParameterOutOfRange {
            message_id: ScaledIntegers::MESSAGE_ID,
            signal: Some(signal),
        })
    };
    let mut m = ScaledIntegers::try_from([0; 4].as_slice()).unwrap();
    for (value, raw) in [(14, 1), (15, 2), (19, 2), (2554, 255)] {
        m.set_tens(value).unwrap();
        assert_eq!(m.tens_raw_val(), raw, "{value}");
    }
    assert_eq!(m.set_tens(2555), err("Tens"));
    for (value, raw) in [(9, 0), (0, 1), (-9, 1), (-10, 2), (-14, 2)] {
        m.set_negated(value).unwrap();
        assert_eq!(m.negated_raw_val(), raw, "{value}");
    }
    assert_eq!(m.set_negated(10), err("Negated"));
    for (value, raw) in [(-5, -2), (-4, -1), (-1, 0), (1, 0), (4, 1), (5, 2)] {
        m.set_thirds(value).unwrap();
        assert_eq!(m.thirds_raw_val(), raw, "{value}");
    }
    // Rounding must not overflow at the limits of the type
    for raw in i8::MIN..=i8::MAX {
        let half = if raw < 0 { 128 } else { 0 };
        m.set_full(i16::from(raw) * 256 + half).unwrap();
        assert_eq!(m.full_raw_val(), raw);
    }
    assert_eq!(m.set_full(i16::MAX), err("Full"));
}

/// Adding 0.5 before dropping the fraction would result in the next raw value for all of these.
#[test]
fn values_just_below_a_half_and_large_values_are_not_rounded_up() {
    let mut m = Halves::new(0.0, 0.0).unwrap();
    m.set_narrow(0.249_999_99).unwrap();
    assert_eq!(m.narrow_raw_val(), 0);
    m.set_narrow(0.25).unwrap();
    assert_eq!(m.narrow_raw_val(), 1);

    m.set_wide(0.249_999_999_999_999_97).unwrap();
    assert_eq!(m.wide_raw_val(), 0);
    for raw in [(1 << 52) + 1, (1 << 53) - 3, (1 << 53) - 1] {
        m.set_wide_raw_val(raw);
        m.set_wide(m.wide()).unwrap();
        assert_eq!(m.wide_raw_val(), raw);
    }
}

/// Enums of scaled signals have the same rounding, both for described and for other values.
#[test]
fn scaled_enums_keep_all_raw_values() {
    let mut m = ScaledEnums::try_from([0; 5].as_slice()).unwrap();
    for raw in 0..=u8::MAX {
        m.set_tenth_raw_val(raw);
        m.set_tenth(m.tenth()).unwrap();
        assert_eq!(m.tenth_raw_val(), raw);
    }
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

/// `Arbitrary` generates all values of a signal without limits, and not only 0.
#[test]
#[cfg(feature = "arb")]
fn arbitrary_values_of_signals_without_limits() {
    for byte in 1..=u8::MAX {
        let m = UnspecifiedLimits::arbitrary(&mut Unstructured::new(&[byte; 64])).unwrap();
        assert_ne!((m.twelve(), m.scaled(), m.half()), (0, 0, 0.0));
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
    let err = |signal| {
        Err(CanError::ParameterOutOfRange {
            message_id: UnspecifiedLimits::MESSAGE_ID,
            signal: Some(signal),
        })
    };
    let mut m = UnspecifiedLimits::new(1, -2048, 500, -64.0).unwrap();
    assert_eq!(m.raw(), &[0x01, 0x80, 0xff, 0x80, 0, 0, 0, 0]);
    assert_eq!((m.twelve(), m.scaled(), m.half()), (-2048, 500, -64.0));

    assert_eq!(m.set_twelve(2048), err("Twelve"));
    assert_eq!(m.set_scaled(-12), err("Scaled"));
    assert_eq!(m.set_half(64.0), err("Half"));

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
fn remote_frames_are_not_supported() {
    assert!(Foo::new_remote(Foo::MESSAGE_ID, 8).is_none());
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

#[test]
fn clashing_names_are_unique() {
    let m = NameClash::new(1, 2, 3, 4, 5, NameClashState2::On, 6).unwrap();
    assert_eq!(m.raw(), &[1, 2, 3, 4, 5, 1, 6]);
    assert_eq!((m.value(), m.value_raw_val()), (1, 1));
    assert_eq!((m.value_2(), m.value_raw_val_2()), (2, 3));
    assert_eq!((m.raw_2(), m.new_2(), m.try_from_2()), (4, 5, 6));
    assert!(m.state_2() == NameClashState2::On);

    assert_eq!(NameClash2::new(6).unwrap().value(), 6);
    assert_eq!(NameClashState::new(7).unwrap().value(), 7);
    assert_eq!(Result2::new(8).unwrap().value(), 8);
    assert_eq!(Option2::new(9).unwrap().value(), 9);
}

#[test]
fn clashing_multiplexed_names_are_unique() {
    let mut m0 = X4multiplexedNameClashSelectorM0::new();
    m0.set_flag(true).unwrap();
    m0.set_value(1).unwrap();
    // The types differ, but the constants of both signals belong to the message
    let mut m1 = X4multiplexedNameClashSelectorM1::new();
    m1.set_flag(true).unwrap();
    m1.set_value_2(1).unwrap();

    let mut m = X4multiplexedNameClash::new(9, 0).unwrap();
    m.set_m0(m0).unwrap();
    m.set_m1(m1).unwrap();
    assert_eq!(m.m0_2(), 9);
    assert_eq!(m.selector_raw_val(), 1);
}

#[test]
fn clashing_names_of_physical_values_are_unique() {
    let m = PhysValClash::new(true, true, PhysValClashState::On, true).unwrap();
    assert_eq!(m.raw(), &[0b1110]);
    assert!(m.set_state_phys_val_2());
    assert!(m.value_phys_val());
    assert!(m.value_phys_val_2());
}

/// Value descriptions belong to the first signal, even if both get a new name.
#[test]
fn repeated_names_are_unique() {
    let m = RepeatedClash::new(RepeatedClashRaw2::OfFirst, 2).unwrap();
    assert_eq!(m.raw(), &[1, 2]);
    assert!(m.raw_2() == RepeatedClashRaw2::OfFirst);
    assert_eq!(m.raw_3(), 2);

    let m = RepeatedInverted::new(RepeatedInvertedValue::Active, false, true).unwrap();
    assert_eq!(m.raw(), &[0b110]);
    assert!(!m.value_2_phys_val());
    assert!(m.set_value_2_phys_val_2());
}

/// These names do not clash, so both signals keep their name and use the same enum.
#[test]
fn repeated_multiplexed_names_share_an_enum() {
    let mut m0 = RepeatedEnumSelectorM0::new();
    m0.set_flag(RepeatedEnumFlag::On).unwrap();
    let mut m1 = RepeatedEnumSelectorM1::new();
    m1.set_flag(RepeatedEnumFlag::On).unwrap();
    assert!(m0.flag() == m1.flag());
}

/// The numbers must not affect names that are already unique.
#[test]
fn numbers_of_clashing_names_do_not_clash() {
    let m = NumberClash::new(1, NumberClashValue3::OfUpper, NumberClashValue2::OfNumbered).unwrap();
    assert_eq!(m.raw(), &[1, 1, 2]);
    assert!(m.value_3() == NumberClashValue3::OfUpper);
    assert!(m.value_2() == NumberClashValue2::OfNumbered);

    assert_eq!(
        NumberClash3::MESSAGE_ID,
        StandardId::new(1370).unwrap().into()
    );
    assert_eq!(
        NumberClash2::MESSAGE_ID,
        StandardId::new(1371).unwrap().into()
    );
}

/// `no_signals` uses the error type of the main module.
#[test]
fn shared_error_type() {
    fn parse(payload: &[u8]) -> Result<(), CanError> {
        Foo::try_from([0; 4].as_slice())?;
        no_signals::NoSignals::try_from(payload)?;
        Ok(())
    }
    assert_eq!(parse(&[0; 99]), Err(CanError::InvalidPayloadSize));
}
