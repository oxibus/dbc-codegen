/// The name of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_NAME: &str = "example.dbc";
/// The version of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_VERSION: &str = "43";
#[allow(unused_imports)]
use embedded_can::{Id, StandardId, ExtendedId};
#[cfg(feature = "arb")]
use arbitrary::{Arbitrary, Unstructured};
#[cfg(feature = "serde")]
use serde::{Serialize, Deserialize};
/// All messages
#[derive(Clone, Copy)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum Messages {
    /// Foo
    Foo(Foo),
    /// Bar
    Bar(Bar),
    /// _4WD
    X4wd(X4wd),
    /// Amet
    Amet(Amet),
    /// Dolor
    Dolor(Dolor),
    /// MultiplexTest
    MultiplexTest(MultiplexTest),
    /// MultiplexedRanges
    MultiplexedRanges(MultiplexedRanges),
    /// RangesClash
    RangesClash(RangesClash),
    /// MultiplexedBigEndian
    MultiplexedBigEndian(MultiplexedBigEndian),
    /// MultiplexedCanFd
    MultiplexedCanFd(MultiplexedCanFd),
    /// MultiplexedLayouts
    MultiplexedLayouts(MultiplexedLayouts),
    /// IntegerFactorOffset
    IntegerFactorOffset(IntegerFactorOffset),
    /// NegativeFactorTest
    NegativeFactorTest(NegativeFactorTest),
    /// ScaledSignals
    ScaledSignals(ScaledSignals),
    /// RangesWiderThanSignals
    RangesWiderThanSignals(RangesWiderThanSignals),
    /// NarrowPhysicalTypes
    NarrowPhysicalTypes(NarrowPhysicalTypes),
    /// RoundedLimits
    RoundedLimits(RoundedLimits),
    /// LargeOffsets
    LargeOffsets(LargeOffsets),
    /// UnspecifiedLimits
    UnspecifiedLimits(UnspecifiedLimits),
    /// InexactFactors
    InexactFactors(InexactFactors),
    /// InexactLimits
    InexactLimits(InexactLimits),
    /// ScaledIntegers
    ScaledIntegers(ScaledIntegers),
    /// WideFloats
    WideFloats(WideFloats),
    /// IeeeFloats
    IeeeFloats(IeeeFloats),
    /// ScaledFloats
    ScaledFloats(ScaledFloats),
    /// Halves
    Halves(Halves),
    /// BoolMultiplexor
    BoolMultiplexor(BoolMultiplexor),
    /// IntScaledMultiplexor
    IntScaledMultiplexor(IntScaledMultiplexor),
    /// FloatScaledMultiplexor
    FloatScaledMultiplexor(FloatScaledMultiplexor),
    /// BigEndianMultiplexor
    BigEndianMultiplexor(BigEndianMultiplexor),
    /// SignedMultiplexor
    SignedMultiplexor(SignedMultiplexor),
    /// WideMultiplexor
    WideMultiplexor(WideMultiplexor),
    /// ClashingNames
    ClashingNames(ClashingNames),
    /// SingleBits
    SingleBits(SingleBits),
    /// ScaledBits
    ScaledBits(ScaledBits),
    /// ScaledEnums
    ScaledEnums(ScaledEnums),
    /// UnusualEnums
    UnusualEnums(UnusualEnums),
    /// Self_
    XSelf(XSelf),
    /// WideEnum
    WideEnum(WideEnum),
    /// MultiplexedEnum
    MultiplexedEnum(MultiplexedEnum),
    /// LargerIntsWithOffsets
    LargerIntsWithOffsets(LargerIntsWithOffsets),
    /// NameClash
    NameClash(NameClash),
    /// NAME_CLASH_2
    NameClash2(NameClash2),
    /// NameClashState
    NameClashState(NameClashState),
    /// Result_2
    Result2(Result2),
    /// Option_2
    Option2(Option2),
    /// NumberClash
    NumberClash(NumberClash),
    /// Number_Clash_3
    NumberClash3(NumberClash3),
    /// NumberClash2
    NumberClash2(NumberClash2),
    /// PhysValClash
    PhysValClash(PhysValClash),
    /// RepeatedClash
    RepeatedClash(RepeatedClash),
    /// RepeatedEnum
    RepeatedEnum(RepeatedEnum),
    /// RepeatedInverted
    RepeatedInverted(RepeatedInverted),
    /// _4MultiplexedNameClash
    X4multiplexedNameClash(X4multiplexedNameClash),
    /// MsgWithoutSignals
    MsgWithoutSignals(MsgWithoutSignals),
    /// TruncatedBeSignal
    TruncatedBeSignal(TruncatedBeSignal),
    /// TruncatedLeSignal
    TruncatedLeSignal(TruncatedLeSignal),
    /// MsgExtendedId
    MsgExtendedId(MsgExtendedId),
}
impl Messages {
    /// Read message from CAN frame
    #[inline(never)]
    pub fn from_can_message(id: Id, payload: &[u8]) -> Result<Self, CanError> {
        let res = match id {
            Foo::MESSAGE_ID => Messages::Foo(Foo::try_from(payload)?),
            Bar::MESSAGE_ID => Messages::Bar(Bar::try_from(payload)?),
            X4wd::MESSAGE_ID => Messages::X4wd(X4wd::try_from(payload)?),
            Amet::MESSAGE_ID => Messages::Amet(Amet::try_from(payload)?),
            Dolor::MESSAGE_ID => Messages::Dolor(Dolor::try_from(payload)?),
            MultiplexTest::MESSAGE_ID => {
                Messages::MultiplexTest(MultiplexTest::try_from(payload)?)
            }
            MultiplexedRanges::MESSAGE_ID => {
                Messages::MultiplexedRanges(MultiplexedRanges::try_from(payload)?)
            }
            RangesClash::MESSAGE_ID => {
                Messages::RangesClash(RangesClash::try_from(payload)?)
            }
            MultiplexedBigEndian::MESSAGE_ID => {
                Messages::MultiplexedBigEndian(MultiplexedBigEndian::try_from(payload)?)
            }
            MultiplexedCanFd::MESSAGE_ID => {
                Messages::MultiplexedCanFd(MultiplexedCanFd::try_from(payload)?)
            }
            MultiplexedLayouts::MESSAGE_ID => {
                Messages::MultiplexedLayouts(MultiplexedLayouts::try_from(payload)?)
            }
            IntegerFactorOffset::MESSAGE_ID => {
                Messages::IntegerFactorOffset(IntegerFactorOffset::try_from(payload)?)
            }
            NegativeFactorTest::MESSAGE_ID => {
                Messages::NegativeFactorTest(NegativeFactorTest::try_from(payload)?)
            }
            ScaledSignals::MESSAGE_ID => {
                Messages::ScaledSignals(ScaledSignals::try_from(payload)?)
            }
            RangesWiderThanSignals::MESSAGE_ID => {
                Messages::RangesWiderThanSignals(
                    RangesWiderThanSignals::try_from(payload)?,
                )
            }
            NarrowPhysicalTypes::MESSAGE_ID => {
                Messages::NarrowPhysicalTypes(NarrowPhysicalTypes::try_from(payload)?)
            }
            RoundedLimits::MESSAGE_ID => {
                Messages::RoundedLimits(RoundedLimits::try_from(payload)?)
            }
            LargeOffsets::MESSAGE_ID => {
                Messages::LargeOffsets(LargeOffsets::try_from(payload)?)
            }
            UnspecifiedLimits::MESSAGE_ID => {
                Messages::UnspecifiedLimits(UnspecifiedLimits::try_from(payload)?)
            }
            InexactFactors::MESSAGE_ID => {
                Messages::InexactFactors(InexactFactors::try_from(payload)?)
            }
            InexactLimits::MESSAGE_ID => {
                Messages::InexactLimits(InexactLimits::try_from(payload)?)
            }
            ScaledIntegers::MESSAGE_ID => {
                Messages::ScaledIntegers(ScaledIntegers::try_from(payload)?)
            }
            WideFloats::MESSAGE_ID => {
                Messages::WideFloats(WideFloats::try_from(payload)?)
            }
            IeeeFloats::MESSAGE_ID => {
                Messages::IeeeFloats(IeeeFloats::try_from(payload)?)
            }
            ScaledFloats::MESSAGE_ID => {
                Messages::ScaledFloats(ScaledFloats::try_from(payload)?)
            }
            Halves::MESSAGE_ID => Messages::Halves(Halves::try_from(payload)?),
            BoolMultiplexor::MESSAGE_ID => {
                Messages::BoolMultiplexor(BoolMultiplexor::try_from(payload)?)
            }
            IntScaledMultiplexor::MESSAGE_ID => {
                Messages::IntScaledMultiplexor(IntScaledMultiplexor::try_from(payload)?)
            }
            FloatScaledMultiplexor::MESSAGE_ID => {
                Messages::FloatScaledMultiplexor(
                    FloatScaledMultiplexor::try_from(payload)?,
                )
            }
            BigEndianMultiplexor::MESSAGE_ID => {
                Messages::BigEndianMultiplexor(BigEndianMultiplexor::try_from(payload)?)
            }
            SignedMultiplexor::MESSAGE_ID => {
                Messages::SignedMultiplexor(SignedMultiplexor::try_from(payload)?)
            }
            WideMultiplexor::MESSAGE_ID => {
                Messages::WideMultiplexor(WideMultiplexor::try_from(payload)?)
            }
            ClashingNames::MESSAGE_ID => {
                Messages::ClashingNames(ClashingNames::try_from(payload)?)
            }
            SingleBits::MESSAGE_ID => {
                Messages::SingleBits(SingleBits::try_from(payload)?)
            }
            ScaledBits::MESSAGE_ID => {
                Messages::ScaledBits(ScaledBits::try_from(payload)?)
            }
            ScaledEnums::MESSAGE_ID => {
                Messages::ScaledEnums(ScaledEnums::try_from(payload)?)
            }
            UnusualEnums::MESSAGE_ID => {
                Messages::UnusualEnums(UnusualEnums::try_from(payload)?)
            }
            XSelf::MESSAGE_ID => Messages::XSelf(XSelf::try_from(payload)?),
            WideEnum::MESSAGE_ID => Messages::WideEnum(WideEnum::try_from(payload)?),
            MultiplexedEnum::MESSAGE_ID => {
                Messages::MultiplexedEnum(MultiplexedEnum::try_from(payload)?)
            }
            LargerIntsWithOffsets::MESSAGE_ID => {
                Messages::LargerIntsWithOffsets(
                    LargerIntsWithOffsets::try_from(payload)?,
                )
            }
            NameClash::MESSAGE_ID => Messages::NameClash(NameClash::try_from(payload)?),
            NameClash2::MESSAGE_ID => {
                Messages::NameClash2(NameClash2::try_from(payload)?)
            }
            NameClashState::MESSAGE_ID => {
                Messages::NameClashState(NameClashState::try_from(payload)?)
            }
            Result2::MESSAGE_ID => Messages::Result2(Result2::try_from(payload)?),
            Option2::MESSAGE_ID => Messages::Option2(Option2::try_from(payload)?),
            NumberClash::MESSAGE_ID => {
                Messages::NumberClash(NumberClash::try_from(payload)?)
            }
            NumberClash3::MESSAGE_ID => {
                Messages::NumberClash3(NumberClash3::try_from(payload)?)
            }
            NumberClash2::MESSAGE_ID => {
                Messages::NumberClash2(NumberClash2::try_from(payload)?)
            }
            PhysValClash::MESSAGE_ID => {
                Messages::PhysValClash(PhysValClash::try_from(payload)?)
            }
            RepeatedClash::MESSAGE_ID => {
                Messages::RepeatedClash(RepeatedClash::try_from(payload)?)
            }
            RepeatedEnum::MESSAGE_ID => {
                Messages::RepeatedEnum(RepeatedEnum::try_from(payload)?)
            }
            RepeatedInverted::MESSAGE_ID => {
                Messages::RepeatedInverted(RepeatedInverted::try_from(payload)?)
            }
            X4multiplexedNameClash::MESSAGE_ID => {
                Messages::X4multiplexedNameClash(
                    X4multiplexedNameClash::try_from(payload)?,
                )
            }
            MsgWithoutSignals::MESSAGE_ID => {
                Messages::MsgWithoutSignals(MsgWithoutSignals::try_from(payload)?)
            }
            TruncatedBeSignal::MESSAGE_ID => {
                Messages::TruncatedBeSignal(TruncatedBeSignal::try_from(payload)?)
            }
            TruncatedLeSignal::MESSAGE_ID => {
                Messages::TruncatedLeSignal(TruncatedLeSignal::try_from(payload)?)
            }
            MsgExtendedId::MESSAGE_ID => {
                Messages::MsgExtendedId(MsgExtendedId::try_from(payload)?)
            }
            id => return Err(CanError::UnknownMessageId(id)),
        };
        Ok(res)
    }
}
/// Foo
///
/// - Standard ID: 256 (0x100)
/// - Size: 4 bytes
/// - Transmitter: Lorem
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct Foo {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 4],
}
impl Foo {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x100).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 4;
    pub const VOLTAGE_MIN: f32 = 0_f32;
    pub const VOLTAGE_MAX: f32 = 63.999023_f32;
    pub const CURRENT_MIN: f32 = -2048_f32;
    pub const CURRENT_MAX: f32 = 2047.9375_f32;
    /// Constructs a new `Foo` message from values.
    pub fn new(voltage: f32, current: f32) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 4] };
        res.set_voltage(voltage)?;
        res.set_current(current)?;
        Ok(res)
    }
    /// Returns the raw `Foo` message payload.
    pub fn raw(&self) -> &[u8; 4] {
        &self.raw
    }
    /// Returns the value of `Voltage`.
    ///
    /// - Min: 0
    /// - Max: 63.9990234375
    /// - Unit: "V"
    /// - Receivers: Vector__XXX
    /// - Factor: 0.000976562
    /// - Offset: 0
    #[inline(always)]
    pub fn voltage(&self) -> f32 {
        let signal = u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8);
        let factor = 0.000976562_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `Voltage`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn voltage_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `Voltage`.
    #[inline(always)]
    pub fn set_voltage_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `Voltage`.
    #[inline(always)]
    pub fn set_voltage(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_f32..=63.999023_f32).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Foo::MESSAGE_ID,
                signal: Some("Voltage"),
            });
        }
        let factor = 0.000976562_f32;
        let offset = 0_f32;
        let value = (value - offset) / factor;
        if !(value > -0.5_f32 && value < 65535.5_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Foo::MESSAGE_ID,
                signal: Some("Voltage"),
            });
        }
        let value = (value + 0.49999997_f32) as u16;
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `Current`.
    ///
    /// - Min: -2048
    /// - Max: 2047.9375
    /// - Unit: "A"
    /// - Receivers: Vector__XXX
    /// - Factor: 0.0625
    /// - Offset: 0
    #[inline(always)]
    pub fn current(&self) -> f32 {
        let signal = (u16::from(self.raw[0]) | (u16::from(self.raw[1]) << 8))
            .cast_signed();
        let factor = 0.0625_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `Current`.
    ///
    /// - Start bit: 0
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn current_raw_val(&self) -> i16 {
        (u16::from(self.raw[0]) | (u16::from(self.raw[1]) << 8)).cast_signed()
    }
    /// Sets the raw value of `Current`.
    #[inline(always)]
    pub fn set_current_raw_val(&mut self, value: i16) {
        let value = u16::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `Current`.
    #[inline(always)]
    pub fn set_current(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(-2048_f32..=2047.9375_f32).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Foo::MESSAGE_ID,
                signal: Some("Current"),
            });
        }
        let factor = 0.0625_f32;
        let offset = 0_f32;
        let value = (value - offset) / factor;
        if !(value > -32768.5_f32 && value < 32767.5_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Foo::MESSAGE_ID,
                signal: Some("Current"),
            });
        }
        let value = (value + 0.49999997_f32.copysign(value)) as i16;
        let value = u16::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for Foo {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 4 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 4];
        raw.copy_from_slice(&payload[..4]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for Foo {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for Foo {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("Foo")
                .field("voltage", &self.voltage())
                .field("current", &self.current())
                .finish()
        } else {
            f.debug_tuple("Foo").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Foo {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f, "Foo {{ Voltage={:?} Current={:?} }}", self.voltage(), self.current(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for Foo {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        Foo::new(
                u.float_in_range(0_f32..=63.99899_f32)?,
                u.float_in_range(-2048_f32..=2047.9375_f32)?,
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Bar
///
/// - Standard ID: 512 (0x200)
/// - Size: 8 bytes
/// - Transmitter: Ipsum
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct Bar {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 8],
}
impl Bar {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x200).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const ONE_MIN: u8 = 0_u8;
    pub const ONE_MAX: u8 = 3_u8;
    pub const TWO_MIN: f32 = 0_f32;
    pub const TWO_MAX: f32 = 100_f32;
    pub const THREE_MIN: u8 = 0_u8;
    pub const THREE_MAX: u8 = 7_u8;
    pub const FOUR_MIN: u8 = 0_u8;
    pub const FOUR_MAX: u8 = 3_u8;
    /// Constructs a new `Bar` message from values.
    pub fn new(
        one: u8,
        two: f32,
        three: BarThree,
        four: BarFour,
        xtype: BarType,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_one(one)?;
        res.set_two(two)?;
        res.set_three(three)?;
        res.set_four(four)?;
        res.set_xtype(xtype)?;
        Ok(res)
    }
    /// Returns the raw `Bar` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `One`.
    ///
    /// - Min: 0
    /// - Max: 3
    /// - Unit: Not specified
    /// - Receivers: Dolor
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn one(&self) -> u8 {
        self.one_raw_val()
    }
    /// Returns the raw value of `One`.
    ///
    /// - Start bit: 15
    /// - Signal size: 2 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn one_raw_val(&self) -> u8 {
        self.raw[1] >> 6
    }
    /// Sets the raw value of `One`.
    #[inline(always)]
    pub fn set_one_raw_val(&mut self, value: u8) {
        self.raw[1] = (self.raw[1] & 0x3f) | ((value << 6) & 0xc0);
    }
    /// Sets the value of `One`.
    #[inline(always)]
    pub fn set_one(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=3_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Bar::MESSAGE_ID,
                signal: Some("One"),
            });
        }
        if !(0..=3).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Bar::MESSAGE_ID,
                signal: Some("One"),
            });
        }
        self.raw[1] = (self.raw[1] & 0x3f) | ((value << 6) & 0xc0);
        Ok(())
    }
    /// Returns the value of `Two`.
    ///
    /// - Min: 0
    /// - Max: 100
    /// - Unit: "%"
    /// - Receivers: Dolor
    /// - Factor: 0.39
    /// - Offset: 0
    #[inline(always)]
    pub fn two(&self) -> f32 {
        let signal = self.raw[0];
        let factor = 0.39_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `Two`.
    ///
    /// - Start bit: 7
    /// - Signal size: 8 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn two_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `Two`.
    #[inline(always)]
    pub fn set_two_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Sets the value of `Two`.
    #[inline(always)]
    pub fn set_two(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_f32..=100_f32).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Bar::MESSAGE_ID,
                signal: Some("Two"),
            });
        }
        let factor = 0.39_f32;
        let offset = 0_f32;
        let value = (value - offset) / factor;
        if !(value > -0.5_f32 && value < 255.5_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Bar::MESSAGE_ID,
                signal: Some("Two"),
            });
        }
        let value = (value + 0.49999997_f32) as u8;
        self.raw[0] = value;
        Ok(())
    }
    /// Returns the value of `Three`.
    ///
    /// - Min: 0
    /// - Max: 7
    /// - Unit: Not specified
    /// - Receivers: Dolor
    #[inline(always)]
    pub fn three(&self) -> BarThree {
        match self.three_raw_val() {
            0 => BarThree::Off,
            1 => BarThree::On,
            2 => BarThree::Oner,
            3 => BarThree::Onest,
            _ => BarThree::Other(self.three_phys_val()),
        }
    }
    /// Returns the physical value of `Three`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn three_phys_val(&self) -> u8 {
        self.three_raw_val()
    }
    /// Returns the raw value of `Three`.
    ///
    /// - Start bit: 13
    /// - Signal size: 3 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn three_raw_val(&self) -> u8 {
        (self.raw[1] >> 3) & 0x07
    }
    /// Sets the raw value of `Three`.
    #[inline(always)]
    pub fn set_three_raw_val(&mut self, value: u8) {
        self.raw[1] = (self.raw[1] & 0xc7) | ((value << 3) & 0x38);
    }
    /// Sets the value of `Three`.
    #[inline(always)]
    pub fn set_three(&mut self, value: BarThree) -> Result<(), CanError> {
        let value = match value {
            BarThree::Off => 0,
            BarThree::On => 1,
            BarThree::Oner => 2,
            BarThree::Onest => 3,
            BarThree::Other(v) => return self.set_three_phys_val(v),
        };
        self.set_three_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `Three`.
    #[inline(always)]
    pub fn set_three_phys_val(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=7_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Bar::MESSAGE_ID,
                signal: Some("Three"),
            });
        }
        if !(0..=7).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Bar::MESSAGE_ID,
                signal: Some("Three"),
            });
        }
        self.raw[1] = (self.raw[1] & 0xc7) | ((value << 3) & 0x38);
        Ok(())
    }
    /// Returns the value of `Four`.
    ///
    /// - Min: 0
    /// - Max: 3
    /// - Unit: Not specified
    /// - Receivers: Dolor
    #[inline(always)]
    pub fn four(&self) -> BarFour {
        match self.four_raw_val() {
            0 => BarFour::Off,
            1 => BarFour::On,
            2 => BarFour::Oner,
            3 => BarFour::Onest,
            _ => BarFour::Other(self.four_phys_val()),
        }
    }
    /// Returns the physical value of `Four`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn four_phys_val(&self) -> u8 {
        self.four_raw_val()
    }
    /// Returns the raw value of `Four`.
    ///
    /// - Start bit: 10
    /// - Signal size: 2 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn four_raw_val(&self) -> u8 {
        (self.raw[1] >> 1) & 0x03
    }
    /// Sets the raw value of `Four`.
    #[inline(always)]
    pub fn set_four_raw_val(&mut self, value: u8) {
        self.raw[1] = (self.raw[1] & 0xf9) | ((value << 1) & 0x06);
    }
    /// Sets the value of `Four`.
    #[inline(always)]
    pub fn set_four(&mut self, value: BarFour) -> Result<(), CanError> {
        let value = match value {
            BarFour::Off => 0,
            BarFour::On => 1,
            BarFour::Oner => 2,
            BarFour::Onest => 3,
            BarFour::Other(v) => return self.set_four_phys_val(v),
        };
        self.set_four_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `Four`.
    #[inline(always)]
    pub fn set_four_phys_val(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=3_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Bar::MESSAGE_ID,
                signal: Some("Four"),
            });
        }
        if !(0..=3).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Bar::MESSAGE_ID,
                signal: Some("Four"),
            });
        }
        self.raw[1] = (self.raw[1] & 0xf9) | ((value << 1) & 0x06);
        Ok(())
    }
    /// Returns the value of `Type`.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: "boolean"
    /// - Receivers: Dolor
    #[inline(always)]
    pub fn xtype(&self) -> BarType {
        match self.xtype_raw_val() {
            0 => BarType::X0off,
            1 => BarType::X1on,
            _ => BarType::Other(self.xtype_phys_val()),
        }
    }
    /// Returns the physical value of `Type`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn xtype_phys_val(&self) -> bool {
        self.xtype_raw_val() == 1
    }
    /// Returns the raw value of `Type`.
    ///
    /// - Start bit: 30
    /// - Signal size: 1 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn xtype_raw_val(&self) -> u8 {
        (self.raw[3] >> 6) & 0x01
    }
    /// Sets the raw value of `Type`.
    #[inline(always)]
    pub fn set_xtype_raw_val(&mut self, value: u8) {
        self.raw[3] = (self.raw[3] & 0xbf) | ((value << 6) & 0x40);
    }
    /// Sets the value of `Type`.
    #[inline(always)]
    pub fn set_xtype(&mut self, value: BarType) -> Result<(), CanError> {
        let value = match value {
            BarType::X0off => 0,
            BarType::X1on => 1,
            BarType::Other(v) => return self.set_xtype_phys_val(v),
        };
        self.set_xtype_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `Type`.
    #[inline(always)]
    pub fn set_xtype_phys_val(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[3] = (self.raw[3] & 0xbf) | ((value << 6) & 0x40);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for Bar {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for Bar {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for Bar {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("Bar")
                .field("one", &self.one())
                .field("two", &self.two())
                .field("three", &self.three())
                .field("four", &self.four())
                .field("xtype", &self.xtype())
                .finish()
        } else {
            f.debug_tuple("Bar").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Bar {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f, "Bar {{ One={:?} Two={:?} Three={:?} Four={:?} Type={:?} }}", self.one(),
            self.two(), self.three(), self.four(), self.xtype(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for Bar {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        Bar::new(
                u.int_in_range(0..=3)?,
                u.float_in_range(0_f32..=99.45_f32)?,
                BarThree::Other(u.int_in_range(0..=7)?),
                BarFour::Other(u.int_in_range(0..=3)?),
                BarType::Other(u.int_in_range(0..=1)? == 1),
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for Three
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum BarThree {
    Off,
    On,
    Oner,
    Onest,
    /// The physical value, if the raw value has no description.
    Other(u8),
}
impl From<BarThree> for u8 {
    fn from(val: BarThree) -> u8 {
        match val {
            BarThree::Off => 0,
            BarThree::On => 1,
            BarThree::Oner => 2,
            BarThree::Onest => 3,
            BarThree::Other(x) => x,
        }
    }
}
/// Defined values for Four
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum BarFour {
    Off,
    On,
    Oner,
    Onest,
    /// The physical value, if the raw value has no description.
    Other(u8),
}
impl From<BarFour> for u8 {
    fn from(val: BarFour) -> u8 {
        match val {
            BarFour::Off => 0,
            BarFour::On => 1,
            BarFour::Oner => 2,
            BarFour::Onest => 3,
            BarFour::Other(x) => x,
        }
    }
}
/// Defined values for Type
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum BarType {
    X0off,
    X1on,
    /// The physical value, if the raw value has no description.
    Other(bool),
}
impl From<BarType> for bool {
    fn from(val: BarType) -> bool {
        match val {
            BarType::X0off => false,
            BarType::X1on => true,
            BarType::Other(x) => x,
        }
    }
}
/// _4WD
///
/// - Standard ID: 768 (0x300)
/// - Size: 8 bytes
/// - Transmitter: Ipsum
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct X4wd {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 8],
}
impl X4wd {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x300).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const X4DRIVE_MIN: u8 = 0_u8;
    pub const X4DRIVE_MAX: u8 = 7_u8;
    /// Constructs a new `_4WD` message from values.
    pub fn new(x4drive: X4wd4drive) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_x4drive(x4drive)?;
        Ok(res)
    }
    /// Returns the raw `_4WD` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `_4DRIVE`.
    ///
    /// - Min: 0
    /// - Max: 7
    /// - Unit: Not specified
    /// - Receivers: Dolor
    #[inline(always)]
    pub fn x4drive(&self) -> X4wd4drive {
        match self.x4drive_raw_val() {
            0 => X4wd4drive::Off,
            1 => X4wd4drive::X2wd,
            2 => X4wd4drive::X4wd,
            3 => X4wd4drive::All,
            _ => X4wd4drive::Other(self.x4drive_phys_val()),
        }
    }
    /// Returns the physical value of `_4DRIVE`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn x4drive_phys_val(&self) -> u8 {
        self.x4drive_raw_val()
    }
    /// Returns the raw value of `_4DRIVE`.
    ///
    /// - Start bit: 13
    /// - Signal size: 3 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn x4drive_raw_val(&self) -> u8 {
        (self.raw[1] >> 3) & 0x07
    }
    /// Sets the raw value of `_4DRIVE`.
    #[inline(always)]
    pub fn set_x4drive_raw_val(&mut self, value: u8) {
        self.raw[1] = (self.raw[1] & 0xc7) | ((value << 3) & 0x38);
    }
    /// Sets the value of `_4DRIVE`.
    #[inline(always)]
    pub fn set_x4drive(&mut self, value: X4wd4drive) -> Result<(), CanError> {
        let value = match value {
            X4wd4drive::Off => 0,
            X4wd4drive::X2wd => 1,
            X4wd4drive::X4wd => 2,
            X4wd4drive::All => 3,
            X4wd4drive::Other(v) => return self.set_x4drive_phys_val(v),
        };
        self.set_x4drive_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `_4DRIVE`.
    #[inline(always)]
    pub fn set_x4drive_phys_val(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=7_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: X4wd::MESSAGE_ID,
                signal: Some("_4DRIVE"),
            });
        }
        if !(0..=7).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: X4wd::MESSAGE_ID,
                signal: Some("_4DRIVE"),
            });
        }
        self.raw[1] = (self.raw[1] & 0xc7) | ((value << 3) & 0x38);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for X4wd {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for X4wd {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for X4wd {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("X4wd").field("x4drive", &self.x4drive()).finish()
        } else {
            f.debug_tuple("X4wd").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for X4wd {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "X4wd {{ _4DRIVE={:?} }}", self.x4drive(),);
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for X4wd {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        X4wd::new(X4wd4drive::Other(u.int_in_range(0..=7)?))
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for _4DRIVE
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum X4wd4drive {
    Off,
    X2wd,
    X4wd,
    All,
    /// The physical value, if the raw value has no description.
    Other(u8),
}
impl From<X4wd4drive> for u8 {
    fn from(val: X4wd4drive) -> u8 {
        match val {
            X4wd4drive::Off => 0,
            X4wd4drive::X2wd => 1,
            X4wd4drive::X4wd => 2,
            X4wd4drive::All => 3,
            X4wd4drive::Other(x) => x,
        }
    }
}
/// Amet
///
/// - Standard ID: 1024 (0x400)
/// - Size: 8 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct Amet {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 8],
}
impl Amet {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x400).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const ONE_MIN: u8 = 0_u8;
    pub const ONE_MAX: u8 = 3_u8;
    pub const TWO_MIN: f32 = 0_f32;
    pub const TWO_MAX: f32 = 100_f32;
    pub const THREE_MIN: u8 = 0_u8;
    pub const THREE_MAX: u8 = 7_u8;
    pub const FOUR_MIN: u8 = 0_u8;
    pub const FOUR_MAX: u8 = 3_u8;
    /// Constructs a new `Amet` message from values.
    pub fn new(
        one: u8,
        two: f32,
        three: u8,
        four: u8,
        five: bool,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_one(one)?;
        res.set_two(two)?;
        res.set_three(three)?;
        res.set_four(four)?;
        res.set_five(five)?;
        Ok(res)
    }
    /// Returns the raw `Amet` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `One`.
    ///
    /// - Min: 0
    /// - Max: 3
    /// - Unit: Not specified
    /// - Receivers: Dolor
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn one(&self) -> u8 {
        self.one_raw_val()
    }
    /// Returns the raw value of `One`.
    ///
    /// - Start bit: 15
    /// - Signal size: 2 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn one_raw_val(&self) -> u8 {
        self.raw[1] >> 6
    }
    /// Sets the raw value of `One`.
    #[inline(always)]
    pub fn set_one_raw_val(&mut self, value: u8) {
        self.raw[1] = (self.raw[1] & 0x3f) | ((value << 6) & 0xc0);
    }
    /// Sets the value of `One`.
    #[inline(always)]
    pub fn set_one(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=3_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Amet::MESSAGE_ID,
                signal: Some("One"),
            });
        }
        if !(0..=3).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Amet::MESSAGE_ID,
                signal: Some("One"),
            });
        }
        self.raw[1] = (self.raw[1] & 0x3f) | ((value << 6) & 0xc0);
        Ok(())
    }
    /// Returns the value of `Two`.
    ///
    /// - Min: 0
    /// - Max: 100
    /// - Unit: "%"
    /// - Receivers: Dolor
    /// - Factor: 0.39
    /// - Offset: 0
    #[inline(always)]
    pub fn two(&self) -> f32 {
        let signal = self.raw[0];
        let factor = 0.39_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `Two`.
    ///
    /// - Start bit: 7
    /// - Signal size: 8 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn two_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `Two`.
    #[inline(always)]
    pub fn set_two_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Sets the value of `Two`.
    #[inline(always)]
    pub fn set_two(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_f32..=100_f32).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Amet::MESSAGE_ID,
                signal: Some("Two"),
            });
        }
        let factor = 0.39_f32;
        let offset = 0_f32;
        let value = (value - offset) / factor;
        if !(value > -0.5_f32 && value < 255.5_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Amet::MESSAGE_ID,
                signal: Some("Two"),
            });
        }
        let value = (value + 0.49999997_f32) as u8;
        self.raw[0] = value;
        Ok(())
    }
    /// Returns the value of `Three`.
    ///
    /// - Min: 0
    /// - Max: 7
    /// - Unit: Not specified
    /// - Receivers: Dolor
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn three(&self) -> u8 {
        self.three_raw_val()
    }
    /// Returns the raw value of `Three`.
    ///
    /// - Start bit: 20
    /// - Signal size: 3 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn three_raw_val(&self) -> u8 {
        (self.raw[2] >> 2) & 0x07
    }
    /// Sets the raw value of `Three`.
    #[inline(always)]
    pub fn set_three_raw_val(&mut self, value: u8) {
        self.raw[2] = (self.raw[2] & 0xe3) | ((value << 2) & 0x1c);
    }
    /// Sets the value of `Three`.
    #[inline(always)]
    pub fn set_three(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=7_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Amet::MESSAGE_ID,
                signal: Some("Three"),
            });
        }
        if !(0..=7).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Amet::MESSAGE_ID,
                signal: Some("Three"),
            });
        }
        self.raw[2] = (self.raw[2] & 0xe3) | ((value << 2) & 0x1c);
        Ok(())
    }
    /// Returns the value of `Four`.
    ///
    /// - Min: 0
    /// - Max: 3
    /// - Unit: Not specified
    /// - Receivers: Dolor
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn four(&self) -> u8 {
        self.four_raw_val()
    }
    /// Returns the raw value of `Four`.
    ///
    /// - Start bit: 30
    /// - Signal size: 2 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn four_raw_val(&self) -> u8 {
        (self.raw[3] >> 5) & 0x03
    }
    /// Sets the raw value of `Four`.
    #[inline(always)]
    pub fn set_four_raw_val(&mut self, value: u8) {
        self.raw[3] = (self.raw[3] & 0x9f) | ((value << 5) & 0x60);
    }
    /// Sets the value of `Four`.
    #[inline(always)]
    pub fn set_four(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=3_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Amet::MESSAGE_ID,
                signal: Some("Four"),
            });
        }
        if !(0..=3).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Amet::MESSAGE_ID,
                signal: Some("Four"),
            });
        }
        self.raw[3] = (self.raw[3] & 0x9f) | ((value << 5) & 0x60);
        Ok(())
    }
    /// Returns the value of `Five`.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: "boolean"
    /// - Receivers: Dolor
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn five(&self) -> bool {
        self.five_raw_val() == 1
    }
    /// Returns the raw value of `Five`.
    ///
    /// - Start bit: 40
    /// - Signal size: 1 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn five_raw_val(&self) -> u8 {
        self.raw[5] & 0x01
    }
    /// Sets the raw value of `Five`.
    #[inline(always)]
    pub fn set_five_raw_val(&mut self, value: u8) {
        self.raw[5] = (self.raw[5] & 0xfe) | (value & 0x01);
    }
    /// Sets the value of `Five`.
    #[inline(always)]
    pub fn set_five(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[5] = (self.raw[5] & 0xfe) | (value & 0x01);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for Amet {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for Amet {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for Amet {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("Amet")
                .field("one", &self.one())
                .field("two", &self.two())
                .field("three", &self.three())
                .field("four", &self.four())
                .field("five", &self.five())
                .finish()
        } else {
            f.debug_tuple("Amet").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Amet {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f, "Amet {{ One={:?} Two={:?} Three={:?} Four={:?} Five={:?} }}", self.one(),
            self.two(), self.three(), self.four(), self.five(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for Amet {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        Amet::new(
                u.int_in_range(0..=3)?,
                u.float_in_range(0_f32..=99.45_f32)?,
                u.int_in_range(0..=7)?,
                u.int_in_range(0..=3)?,
                u.int_in_range(0..=1)? == 1,
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Dolor
///
/// - Standard ID: 1028 (0x404)
/// - Size: 8 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct Dolor {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 8],
}
impl Dolor {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x404).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const ONE_FLOAT_MIN: f32 = 0_f32;
    pub const ONE_FLOAT_MAX: f32 = 130_f32;
    /// Constructs a new `Dolor` message from values.
    pub fn new(one_float: DolorOneFloat) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_one_float(one_float)?;
        Ok(res)
    }
    /// Returns the raw `Dolor` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `OneFloat`.
    ///
    /// - Min: 0
    /// - Max: 130
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn one_float(&self) -> DolorOneFloat {
        match self.one_float_raw_val() {
            3 => DolorOneFloat::Dolor,
            5 => DolorOneFloat::XOther,
            _ => DolorOneFloat::Other(self.one_float_phys_val()),
        }
    }
    /// Returns the physical value of `OneFloat`, even if the raw value has a description.
    ///
    /// - Factor: 0.5
    /// - Offset: 0
    #[inline(always)]
    pub fn one_float_phys_val(&self) -> f32 {
        let signal = (u16::from(self.raw[0] & 0x01) << 11)
            | (u16::from(self.raw[1]) << 3) | u16::from(self.raw[2] >> 5);
        let factor = 0.5_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `OneFloat`.
    ///
    /// - Start bit: 0
    /// - Signal size: 12 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn one_float_raw_val(&self) -> u16 {
        (u16::from(self.raw[0] & 0x01) << 11) | (u16::from(self.raw[1]) << 3)
            | u16::from(self.raw[2] >> 5)
    }
    /// Sets the raw value of `OneFloat`.
    #[inline(always)]
    pub fn set_one_float_raw_val(&mut self, value: u16) {
        self.raw[0] = (self.raw[0] & 0xfe) | ((value >> 11).to_le_bytes()[0] & 0x01);
        self.raw[1] = (value >> 3).to_le_bytes()[0];
        self.raw[2] = (self.raw[2] & 0x1f) | ((value.to_le_bytes()[0] << 5) & 0xe0);
    }
    /// Sets the value of `OneFloat`.
    #[inline(always)]
    pub fn set_one_float(&mut self, value: DolorOneFloat) -> Result<(), CanError> {
        let value = match value {
            DolorOneFloat::Dolor => 3,
            DolorOneFloat::XOther => 5,
            DolorOneFloat::Other(v) => return self.set_one_float_phys_val(v),
        };
        self.set_one_float_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `OneFloat`.
    #[inline(always)]
    pub fn set_one_float_phys_val(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_f32..=130_f32).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Dolor::MESSAGE_ID,
                signal: Some("OneFloat"),
            });
        }
        let factor = 0.5_f32;
        let offset = 0_f32;
        let value = (value - offset) / factor;
        if !(value > -0.5_f32 && value < 4095.5_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Dolor::MESSAGE_ID,
                signal: Some("OneFloat"),
            });
        }
        let value = (value + 0.49999997_f32) as u16;
        let value = value.clamp(0, 4095);
        self.raw[0] = (self.raw[0] & 0xfe) | ((value >> 11).to_le_bytes()[0] & 0x01);
        self.raw[1] = (value >> 3).to_le_bytes()[0];
        self.raw[2] = (self.raw[2] & 0x1f) | ((value.to_le_bytes()[0] << 5) & 0xe0);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for Dolor {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for Dolor {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for Dolor {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("Dolor").field("one_float", &self.one_float()).finish()
        } else {
            f.debug_tuple("Dolor").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dolor {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Dolor {{ OneFloat={:?} }}", self.one_float(),);
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for Dolor {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        Dolor::new(DolorOneFloat::Other(u.float_in_range(0_f32..=130_f32)?))
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for OneFloat
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum DolorOneFloat {
    Dolor,
    XOther,
    /// The physical value, if the raw value has no description.
    Other(f32),
}
impl DolorOneFloat {
    /// Returns the physical value of `OneFloat`.
    pub fn phys_val(self) -> f32 {
        let signal: u16 = match self {
            DolorOneFloat::Dolor => 3,
            DolorOneFloat::XOther => 5,
            DolorOneFloat::Other(x) => return x,
        };
        let factor = 0.5_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
}
/// MultiplexTest
///
/// - Standard ID: 200 (0xc8)
/// - Size: 8 bytes
/// - Transmitter: SENSOR
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct MultiplexTest {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 8],
}
impl MultiplexTest {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0xc8).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const MULTIPLEXOR_MIN: u8 = 0_u8;
    pub const MULTIPLEXOR_MAX: u8 = 2_u8;
    pub const UNMULTIPLEXED_SIGNAL_MIN: u8 = 0_u8;
    pub const UNMULTIPLEXED_SIGNAL_MAX: u8 = 4_u8;
    pub const MULTIPLEXED_SIGNAL_ZERO_A_MIN: f32 = 0_f32;
    pub const MULTIPLEXED_SIGNAL_ZERO_A_MAX: f32 = 3_f32;
    pub const MULTIPLEXED_SIGNAL_ZERO_B_MIN: f32 = 0_f32;
    pub const MULTIPLEXED_SIGNAL_ZERO_B_MAX: f32 = 3_f32;
    pub const MULTIPLEXED_SIGNAL_ONE_A_MIN: f32 = 0_f32;
    pub const MULTIPLEXED_SIGNAL_ONE_A_MAX: f32 = 6_f32;
    pub const MULTIPLEXED_SIGNAL_ONE_B_MIN: f32 = 0_f32;
    pub const MULTIPLEXED_SIGNAL_ONE_B_MAX: f32 = 6_f32;
    /// Constructs a new `MultiplexTest` message from values.
    pub fn new(multiplexor: u8, unmultiplexed_signal: u8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_multiplexor(multiplexor)?;
        res.set_unmultiplexed_signal(unmultiplexed_signal)?;
        Ok(res)
    }
    /// Returns the raw `MultiplexTest` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the raw value of `Multiplexor`.
    ///
    /// - Start bit: 0
    /// - Signal size: 4 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn multiplexor_raw_val(&self) -> u8 {
        self.raw[0] & 0x0f
    }
    /// Sets the raw value of `Multiplexor`.
    #[allow(dead_code)]
    #[inline(always)]
    fn set_multiplexor_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0xf0) | (value & 0x0f);
    }
    /// Selects the active multiplexed sub-message for `Multiplexor`.
    pub fn multiplexor_multiplexed(
        &self,
    ) -> Result<MultiplexTestMultiplexorIndex, CanError> {
        match self.multiplexor_raw_val() {
            0 => {
                Ok(
                    MultiplexTestMultiplexorIndex::M0(MultiplexTestMultiplexorM0 {
                        raw: self.raw,
                    }),
                )
            }
            1 => {
                Ok(
                    MultiplexTestMultiplexorIndex::M1(MultiplexTestMultiplexorM1 {
                        raw: self.raw,
                    }),
                )
            }
            index => {
                Err(CanError::InvalidMultiplexor {
                    message_id: MultiplexTest::MESSAGE_ID,
                    multiplexor: index.into(),
                })
            }
        }
    }
    /// Sets the value of `Multiplexor`.
    #[inline(always)]
    fn set_multiplexor(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=2_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexTest::MESSAGE_ID,
                signal: Some("Multiplexor"),
            });
        }
        if !(0..=15).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexTest::MESSAGE_ID,
                signal: Some("Multiplexor"),
            });
        }
        self.raw[0] = (self.raw[0] & 0xf0) | (value & 0x0f);
        Ok(())
    }
    /// Sets the raw value of `Multiplexor` to 0, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m0(&mut self, value: MultiplexTestMultiplexorM0) -> Result<(), CanError> {
        self.raw[1] = (self.raw[1] & 0x0f) | (value.raw[1] & 0xf0);
        self.raw[2] = value.raw[2];
        self.raw[3] = (self.raw[3] & 0xf0) | (value.raw[3] & 0x0f);
        self.set_multiplexor_raw_val(0);
        Ok(())
    }
    /// Sets the raw value of `Multiplexor` to 1, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m1(&mut self, value: MultiplexTestMultiplexorM1) -> Result<(), CanError> {
        self.raw[1] = (self.raw[1] & 0x0f) | (value.raw[1] & 0xf0);
        self.raw[2] = value.raw[2];
        self.raw[3] = (self.raw[3] & 0xf0) | (value.raw[3] & 0x0f);
        self.set_multiplexor_raw_val(1);
        Ok(())
    }
    /// Returns the value of `UnmultiplexedSignal`.
    ///
    /// - Min: 0
    /// - Max: 4
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn unmultiplexed_signal(&self) -> u8 {
        self.unmultiplexed_signal_raw_val()
    }
    /// Returns the raw value of `UnmultiplexedSignal`.
    ///
    /// - Start bit: 4
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn unmultiplexed_signal_raw_val(&self) -> u8 {
        (self.raw[0] >> 4) | ((self.raw[1] & 0x0f) << 4)
    }
    /// Sets the raw value of `UnmultiplexedSignal`.
    #[inline(always)]
    pub fn set_unmultiplexed_signal_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0x0f) | ((value << 4) & 0xf0);
        self.raw[1] = (self.raw[1] & 0xf0) | ((value >> 4) & 0x0f);
    }
    /// Sets the value of `UnmultiplexedSignal`.
    #[inline(always)]
    pub fn set_unmultiplexed_signal(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=4_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexTest::MESSAGE_ID,
                signal: Some("UnmultiplexedSignal"),
            });
        }
        self.raw[0] = (self.raw[0] & 0x0f) | ((value << 4) & 0xf0);
        self.raw[1] = (self.raw[1] & 0xf0) | ((value >> 4) & 0x0f);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for MultiplexTest {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for MultiplexTest {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for MultiplexTest {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("MultiplexTest")
                .field("unmultiplexed_signal", &self.unmultiplexed_signal())
                .finish()
        } else {
            f.debug_tuple("MultiplexTest").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MultiplexTest {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f, "MultiplexTest {{ UnmultiplexedSignal={:?} }}", self
            .unmultiplexed_signal(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for MultiplexTest {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        MultiplexTest::new(u.int_in_range(0..=2)?, u.int_in_range(0..=4)?)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for multiplexed signal MultiplexTest
#[derive(Clone, Copy)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum MultiplexTestMultiplexorIndex {
    M0(MultiplexTestMultiplexorM0),
    M1(MultiplexTestMultiplexorM1),
}
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Copy)]
pub struct MultiplexTestMultiplexorM0 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 8],
}
impl Default for MultiplexTestMultiplexorM0 {
    fn default() -> Self {
        Self::new()
    }
}
impl MultiplexTestMultiplexorM0 {
    pub fn new() -> Self {
        Self { raw: [0x00; 8] }
    }
    /// Returns the value of `MultiplexedSignalZeroA`.
    ///
    /// - Min: 0
    /// - Max: 3
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 0.1
    /// - Offset: 0
    #[inline(always)]
    pub fn multiplexed_signal_zero_a(&self) -> f32 {
        let signal = (self.raw[1] >> 4) | ((self.raw[2] & 0x0f) << 4);
        let factor = 0.1_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `MultiplexedSignalZeroA`.
    ///
    /// - Start bit: 12
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn multiplexed_signal_zero_a_raw_val(&self) -> u8 {
        (self.raw[1] >> 4) | ((self.raw[2] & 0x0f) << 4)
    }
    /// Sets the raw value of `MultiplexedSignalZeroA`.
    #[inline(always)]
    pub fn set_multiplexed_signal_zero_a_raw_val(&mut self, value: u8) {
        self.raw[1] = (self.raw[1] & 0x0f) | ((value << 4) & 0xf0);
        self.raw[2] = (self.raw[2] & 0xf0) | ((value >> 4) & 0x0f);
    }
    /// Sets the value of `MultiplexedSignalZeroA`.
    #[inline(always)]
    pub fn set_multiplexed_signal_zero_a(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_f32..=3_f32).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexTest::MESSAGE_ID,
                signal: Some("MultiplexedSignalZeroA"),
            });
        }
        let factor = 0.1_f32;
        let offset = 0_f32;
        let value = (value - offset) / factor;
        if !(value > -0.5_f32 && value < 255.5_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexTest::MESSAGE_ID,
                signal: Some("MultiplexedSignalZeroA"),
            });
        }
        let value = (value + 0.49999997_f32) as u8;
        self.raw[1] = (self.raw[1] & 0x0f) | ((value << 4) & 0xf0);
        self.raw[2] = (self.raw[2] & 0xf0) | ((value >> 4) & 0x0f);
        Ok(())
    }
    /// Returns the value of `MultiplexedSignalZeroB`.
    ///
    /// - Min: 0
    /// - Max: 3
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 0.1
    /// - Offset: 0
    #[inline(always)]
    pub fn multiplexed_signal_zero_b(&self) -> f32 {
        let signal = (self.raw[2] >> 4) | ((self.raw[3] & 0x0f) << 4);
        let factor = 0.1_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `MultiplexedSignalZeroB`.
    ///
    /// - Start bit: 20
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn multiplexed_signal_zero_b_raw_val(&self) -> u8 {
        (self.raw[2] >> 4) | ((self.raw[3] & 0x0f) << 4)
    }
    /// Sets the raw value of `MultiplexedSignalZeroB`.
    #[inline(always)]
    pub fn set_multiplexed_signal_zero_b_raw_val(&mut self, value: u8) {
        self.raw[2] = (self.raw[2] & 0x0f) | ((value << 4) & 0xf0);
        self.raw[3] = (self.raw[3] & 0xf0) | ((value >> 4) & 0x0f);
    }
    /// Sets the value of `MultiplexedSignalZeroB`.
    #[inline(always)]
    pub fn set_multiplexed_signal_zero_b(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_f32..=3_f32).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexTest::MESSAGE_ID,
                signal: Some("MultiplexedSignalZeroB"),
            });
        }
        let factor = 0.1_f32;
        let offset = 0_f32;
        let value = (value - offset) / factor;
        if !(value > -0.5_f32 && value < 255.5_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexTest::MESSAGE_ID,
                signal: Some("MultiplexedSignalZeroB"),
            });
        }
        let value = (value + 0.49999997_f32) as u8;
        self.raw[2] = (self.raw[2] & 0x0f) | ((value << 4) & 0xf0);
        self.raw[3] = (self.raw[3] & 0xf0) | ((value >> 4) & 0x0f);
        Ok(())
    }
}
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Copy)]
pub struct MultiplexTestMultiplexorM1 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 8],
}
impl Default for MultiplexTestMultiplexorM1 {
    fn default() -> Self {
        Self::new()
    }
}
impl MultiplexTestMultiplexorM1 {
    pub fn new() -> Self {
        Self { raw: [0x00; 8] }
    }
    /// Returns the value of `MultiplexedSignalOneA`.
    ///
    /// - Min: 0
    /// - Max: 6
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 0.1
    /// - Offset: 0
    #[inline(always)]
    pub fn multiplexed_signal_one_a(&self) -> f32 {
        let signal = (self.raw[1] >> 4) | ((self.raw[2] & 0x0f) << 4);
        let factor = 0.1_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `MultiplexedSignalOneA`.
    ///
    /// - Start bit: 12
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn multiplexed_signal_one_a_raw_val(&self) -> u8 {
        (self.raw[1] >> 4) | ((self.raw[2] & 0x0f) << 4)
    }
    /// Sets the raw value of `MultiplexedSignalOneA`.
    #[inline(always)]
    pub fn set_multiplexed_signal_one_a_raw_val(&mut self, value: u8) {
        self.raw[1] = (self.raw[1] & 0x0f) | ((value << 4) & 0xf0);
        self.raw[2] = (self.raw[2] & 0xf0) | ((value >> 4) & 0x0f);
    }
    /// Sets the value of `MultiplexedSignalOneA`.
    #[inline(always)]
    pub fn set_multiplexed_signal_one_a(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_f32..=6_f32).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexTest::MESSAGE_ID,
                signal: Some("MultiplexedSignalOneA"),
            });
        }
        let factor = 0.1_f32;
        let offset = 0_f32;
        let value = (value - offset) / factor;
        if !(value > -0.5_f32 && value < 255.5_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexTest::MESSAGE_ID,
                signal: Some("MultiplexedSignalOneA"),
            });
        }
        let value = (value + 0.49999997_f32) as u8;
        self.raw[1] = (self.raw[1] & 0x0f) | ((value << 4) & 0xf0);
        self.raw[2] = (self.raw[2] & 0xf0) | ((value >> 4) & 0x0f);
        Ok(())
    }
    /// Returns the value of `MultiplexedSignalOneB`.
    ///
    /// - Min: 0
    /// - Max: 6
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 0.1
    /// - Offset: 0
    #[inline(always)]
    pub fn multiplexed_signal_one_b(&self) -> f32 {
        let signal = (self.raw[2] >> 4) | ((self.raw[3] & 0x0f) << 4);
        let factor = 0.1_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `MultiplexedSignalOneB`.
    ///
    /// - Start bit: 20
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn multiplexed_signal_one_b_raw_val(&self) -> u8 {
        (self.raw[2] >> 4) | ((self.raw[3] & 0x0f) << 4)
    }
    /// Sets the raw value of `MultiplexedSignalOneB`.
    #[inline(always)]
    pub fn set_multiplexed_signal_one_b_raw_val(&mut self, value: u8) {
        self.raw[2] = (self.raw[2] & 0x0f) | ((value << 4) & 0xf0);
        self.raw[3] = (self.raw[3] & 0xf0) | ((value >> 4) & 0x0f);
    }
    /// Sets the value of `MultiplexedSignalOneB`.
    #[inline(always)]
    pub fn set_multiplexed_signal_one_b(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_f32..=6_f32).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexTest::MESSAGE_ID,
                signal: Some("MultiplexedSignalOneB"),
            });
        }
        let factor = 0.1_f32;
        let offset = 0_f32;
        let value = (value - offset) / factor;
        if !(value > -0.5_f32 && value < 255.5_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexTest::MESSAGE_ID,
                signal: Some("MultiplexedSignalOneB"),
            });
        }
        let value = (value + 0.49999997_f32) as u8;
        self.raw[2] = (self.raw[2] & 0x0f) | ((value << 4) & 0xf0);
        self.raw[3] = (self.raw[3] & 0xf0) | ((value >> 4) & 0x0f);
        Ok(())
    }
}
/// MultiplexedRanges
///
/// - Standard ID: 205 (0xcd)
/// - Size: 3 bytes
/// - Transmitter: SENSOR
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct MultiplexedRanges {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 3],
}
impl MultiplexedRanges {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0xcd).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 3;
    pub const SELECTOR_MIN: u8 = 0_u8;
    pub const SELECTOR_MAX: u8 = 255_u8;
    pub const SHARED_MIN: u8 = 0_u8;
    pub const SHARED_MAX: u8 = 255_u8;
    pub const SINGLE_MIN: u8 = 0_u8;
    pub const SINGLE_MAX: u8 = 255_u8;
    /// Constructs a new `MultiplexedRanges` message from values.
    pub fn new(selector: u8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 3] };
        res.set_selector(selector)?;
        Ok(res)
    }
    /// Returns the raw `MultiplexedRanges` message payload.
    pub fn raw(&self) -> &[u8; 3] {
        &self.raw
    }
    /// Returns the raw value of `Selector`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn selector_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `Selector`.
    #[allow(dead_code)]
    #[inline(always)]
    fn set_selector_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Selects the active multiplexed sub-message for `Selector`.
    pub fn selector_multiplexed(
        &self,
    ) -> Result<MultiplexedRangesSelectorIndex, CanError> {
        match self.selector_raw_val() {
            1 => {
                Ok(
                    MultiplexedRangesSelectorIndex::M1(MultiplexedRangesSelectorM1 {
                        raw: self.raw,
                    }),
                )
            }
            3 => {
                Ok(
                    MultiplexedRangesSelectorIndex::M3(MultiplexedRangesSelectorM3 {
                        raw: self.raw,
                    }),
                )
            }
            4 => {
                Ok(
                    MultiplexedRangesSelectorIndex::M4(MultiplexedRangesSelectorM4 {
                        raw: self.raw,
                    }),
                )
            }
            index => {
                Err(CanError::InvalidMultiplexor {
                    message_id: MultiplexedRanges::MESSAGE_ID,
                    multiplexor: index.into(),
                })
            }
        }
    }
    /// Sets the value of `Selector`.
    #[inline(always)]
    fn set_selector(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexedRanges::MESSAGE_ID,
                signal: Some("Selector"),
            });
        }
        self.raw[0] = value;
        Ok(())
    }
    /// Sets the raw value of `Selector` to 1, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m1(
        &mut self,
        value: MultiplexedRangesSelectorM1,
    ) -> Result<(), CanError> {
        self.raw[1] = value.raw[1];
        self.raw[2] = value.raw[2];
        self.set_selector_raw_val(1);
        Ok(())
    }
    /// Sets the raw value of `Selector` to 3, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m3(
        &mut self,
        value: MultiplexedRangesSelectorM3,
    ) -> Result<(), CanError> {
        self.raw[1] = value.raw[1];
        self.raw[2] = value.raw[2];
        self.set_selector_raw_val(3);
        Ok(())
    }
    /// Sets the raw value of `Selector` to 4, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m4(
        &mut self,
        value: MultiplexedRangesSelectorM4,
    ) -> Result<(), CanError> {
        self.raw[1] = value.raw[1];
        self.raw[2] = value.raw[2];
        self.set_selector_raw_val(4);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for MultiplexedRanges {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 3 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 3];
        raw.copy_from_slice(&payload[..3]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for MultiplexedRanges {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for MultiplexedRanges {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("MultiplexedRanges").finish()
        } else {
            f.debug_tuple("MultiplexedRanges").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MultiplexedRanges {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "MultiplexedRanges {{ }}",);
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for MultiplexedRanges {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        MultiplexedRanges::new(u.int_in_range(0..=255)?)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for multiplexed signal MultiplexedRanges
#[derive(Clone, Copy)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum MultiplexedRangesSelectorIndex {
    M1(MultiplexedRangesSelectorM1),
    M3(MultiplexedRangesSelectorM3),
    M4(MultiplexedRangesSelectorM4),
}
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Copy)]
pub struct MultiplexedRangesSelectorM1 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 3],
}
impl Default for MultiplexedRangesSelectorM1 {
    fn default() -> Self {
        Self::new()
    }
}
impl MultiplexedRangesSelectorM1 {
    pub fn new() -> Self {
        Self { raw: [0x00; 3] }
    }
    /// Returns the value of `Shared`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn shared(&self) -> u8 {
        self.shared_raw_val()
    }
    /// Returns the raw value of `Shared`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn shared_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `Shared`.
    #[inline(always)]
    pub fn set_shared_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Sets the value of `Shared`.
    #[inline(always)]
    pub fn set_shared(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexedRanges::MESSAGE_ID,
                signal: Some("Shared"),
            });
        }
        self.raw[1] = value;
        Ok(())
    }
}
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Copy)]
pub struct MultiplexedRangesSelectorM3 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 3],
}
impl Default for MultiplexedRangesSelectorM3 {
    fn default() -> Self {
        Self::new()
    }
}
impl MultiplexedRangesSelectorM3 {
    pub fn new() -> Self {
        Self { raw: [0x00; 3] }
    }
    /// Returns the value of `Shared`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn shared(&self) -> u8 {
        self.shared_raw_val()
    }
    /// Returns the raw value of `Shared`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn shared_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `Shared`.
    #[inline(always)]
    pub fn set_shared_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Sets the value of `Shared`.
    #[inline(always)]
    pub fn set_shared(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexedRanges::MESSAGE_ID,
                signal: Some("Shared"),
            });
        }
        self.raw[1] = value;
        Ok(())
    }
}
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Copy)]
pub struct MultiplexedRangesSelectorM4 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 3],
}
impl Default for MultiplexedRangesSelectorM4 {
    fn default() -> Self {
        Self::new()
    }
}
impl MultiplexedRangesSelectorM4 {
    pub fn new() -> Self {
        Self { raw: [0x00; 3] }
    }
    /// Returns the value of `Shared`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn shared(&self) -> u8 {
        self.shared_raw_val()
    }
    /// Returns the raw value of `Shared`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn shared_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `Shared`.
    #[inline(always)]
    pub fn set_shared_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Sets the value of `Shared`.
    #[inline(always)]
    pub fn set_shared(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexedRanges::MESSAGE_ID,
                signal: Some("Shared"),
            });
        }
        self.raw[1] = value;
        Ok(())
    }
    /// Returns the value of `Single`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn single(&self) -> u8 {
        self.single_raw_val()
    }
    /// Returns the raw value of `Single`.
    ///
    /// - Start bit: 16
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn single_raw_val(&self) -> u8 {
        self.raw[2]
    }
    /// Sets the raw value of `Single`.
    #[inline(always)]
    pub fn set_single_raw_val(&mut self, value: u8) {
        self.raw[2] = value;
    }
    /// Sets the value of `Single`.
    #[inline(always)]
    pub fn set_single(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexedRanges::MESSAGE_ID,
                signal: Some("Single"),
            });
        }
        self.raw[2] = value;
        Ok(())
    }
}
/// RangesClash
///
/// - Standard ID: 206 (0xce)
/// - Size: 2 bytes
/// - Transmitter: SENSOR
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct RangesClash {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 2],
}
impl RangesClash {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0xce).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 2;
    pub const SELECTOR_MIN: u8 = 0_u8;
    pub const SELECTOR_MAX: u8 = 255_u8;
    /// Constructs a new `RangesClash` message from values.
    pub fn new(selector: u8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 2] };
        res.set_selector(selector)?;
        Ok(res)
    }
    /// Returns the raw `RangesClash` message payload.
    pub fn raw(&self) -> &[u8; 2] {
        &self.raw
    }
    /// Returns the raw value of `Selector`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn selector_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `Selector`.
    #[allow(dead_code)]
    #[inline(always)]
    fn set_selector_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Selects the active multiplexed sub-message for `Selector`.
    pub fn selector_multiplexed(&self) -> Result<RangesClashSelectorIndex, CanError> {
        match self.selector_raw_val() {
            1 => {
                Ok(
                    RangesClashSelectorIndex::M1(RangesClashSelectorM1 {
                        raw: self.raw,
                    }),
                )
            }
            3 => {
                Ok(
                    RangesClashSelectorIndex::M3(RangesClashSelectorM3 {
                        raw: self.raw,
                    }),
                )
            }
            index => {
                Err(CanError::InvalidMultiplexor {
                    message_id: RangesClash::MESSAGE_ID,
                    multiplexor: index.into(),
                })
            }
        }
    }
    /// Sets the value of `Selector`.
    #[inline(always)]
    fn set_selector(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: RangesClash::MESSAGE_ID,
                signal: Some("Selector"),
            });
        }
        self.raw[0] = value;
        Ok(())
    }
    /// Sets the raw value of `Selector` to 1, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m1(&mut self, value: RangesClashSelectorM1) -> Result<(), CanError> {
        self.raw[1] = (self.raw[1] & 0xfc) | (value.raw[1] & 0x03);
        self.set_selector_raw_val(1);
        Ok(())
    }
    /// Sets the raw value of `Selector` to 3, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m3(&mut self, value: RangesClashSelectorM3) -> Result<(), CanError> {
        self.raw[1] = (self.raw[1] & 0xfc) | (value.raw[1] & 0x03);
        self.set_selector_raw_val(3);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for RangesClash {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 2 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 2];
        raw.copy_from_slice(&payload[..2]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for RangesClash {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for RangesClash {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("RangesClash").finish()
        } else {
            f.debug_tuple("RangesClash").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for RangesClash {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "RangesClash {{ }}",);
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for RangesClash {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        RangesClash::new(u.int_in_range(0..=255)?)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for multiplexed signal RangesClash
#[derive(Clone, Copy)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum RangesClashSelectorIndex {
    M1(RangesClashSelectorM1),
    M3(RangesClashSelectorM3),
}
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Copy)]
pub struct RangesClashSelectorM1 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 2],
}
impl Default for RangesClashSelectorM1 {
    fn default() -> Self {
        Self::new()
    }
}
impl RangesClashSelectorM1 {
    pub fn new() -> Self {
        Self { raw: [0x00; 2] }
    }
    /// Returns the value of `Flag`.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn flag(&self) -> bool {
        self.flag_raw_val() == 1
    }
    /// Returns the raw value of `Flag`.
    ///
    /// - Start bit: 8
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn flag_raw_val(&self) -> u8 {
        self.raw[1] & 0x01
    }
    /// Sets the raw value of `Flag`.
    #[inline(always)]
    pub fn set_flag_raw_val(&mut self, value: u8) {
        self.raw[1] = (self.raw[1] & 0xfe) | (value & 0x01);
    }
    /// Sets the value of `Flag`.
    #[inline(always)]
    pub fn set_flag(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[1] = (self.raw[1] & 0xfe) | (value & 0x01);
        Ok(())
    }
}
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Copy)]
pub struct RangesClashSelectorM3 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 2],
}
impl Default for RangesClashSelectorM3 {
    fn default() -> Self {
        Self::new()
    }
}
impl RangesClashSelectorM3 {
    pub fn new() -> Self {
        Self { raw: [0x00; 2] }
    }
    /// Returns the value of `Flag`.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn flag(&self) -> bool {
        self.flag_raw_val() == 1
    }
    /// Returns the raw value of `Flag`.
    ///
    /// - Start bit: 8
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn flag_raw_val(&self) -> u8 {
        self.raw[1] & 0x01
    }
    /// Sets the raw value of `Flag`.
    #[inline(always)]
    pub fn set_flag_raw_val(&mut self, value: u8) {
        self.raw[1] = (self.raw[1] & 0xfe) | (value & 0x01);
    }
    /// Sets the value of `Flag`.
    #[inline(always)]
    pub fn set_flag(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[1] = (self.raw[1] & 0xfe) | (value & 0x01);
        Ok(())
    }
    /// Returns the value of `FLAG_2`.
    ///
    /// Renamed from `FLAG` to avoid a name clash.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn flag_2(&self) -> bool {
        self.flag_2_raw_val() == 1
    }
    /// Returns the raw value of `FLAG_2`.
    ///
    /// - Start bit: 9
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn flag_2_raw_val(&self) -> u8 {
        (self.raw[1] >> 1) & 0x01
    }
    /// Sets the raw value of `FLAG_2`.
    #[inline(always)]
    pub fn set_flag_2_raw_val(&mut self, value: u8) {
        self.raw[1] = (self.raw[1] & 0xfd) | ((value << 1) & 0x02);
    }
    /// Sets the value of `FLAG_2`.
    #[inline(always)]
    pub fn set_flag_2(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[1] = (self.raw[1] & 0xfd) | ((value << 1) & 0x02);
        Ok(())
    }
}
/// MultiplexedBigEndian
///
/// - Standard ID: 201 (0xc9)
/// - Size: 3 bytes
/// - Transmitter: SENSOR
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct MultiplexedBigEndian {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 3],
}
impl MultiplexedBigEndian {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0xc9).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 3;
    pub const SELECTOR_MIN: u8 = 0_u8;
    pub const SELECTOR_MAX: u8 = 15_u8;
    pub const ALWAYS_MIN: u8 = 0_u8;
    pub const ALWAYS_MAX: u8 = 15_u8;
    pub const SHORT_MIN: u8 = 0_u8;
    pub const SHORT_MAX: u8 = 15_u8;
    pub const LONG_MIN: u16 = 0_u16;
    pub const LONG_MAX: u16 = 4095_u16;
    /// Constructs a new `MultiplexedBigEndian` message from values.
    pub fn new(selector: u8, always: u8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 3] };
        res.set_selector(selector)?;
        res.set_always(always)?;
        Ok(res)
    }
    /// Returns the raw `MultiplexedBigEndian` message payload.
    pub fn raw(&self) -> &[u8; 3] {
        &self.raw
    }
    /// Returns the raw value of `Selector`.
    ///
    /// - Start bit: 7
    /// - Signal size: 4 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn selector_raw_val(&self) -> u8 {
        self.raw[0] >> 4
    }
    /// Sets the raw value of `Selector`.
    #[allow(dead_code)]
    #[inline(always)]
    fn set_selector_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0x0f) | ((value << 4) & 0xf0);
    }
    /// Selects the active multiplexed sub-message for `Selector`.
    pub fn selector_multiplexed(
        &self,
    ) -> Result<MultiplexedBigEndianSelectorIndex, CanError> {
        match self.selector_raw_val() {
            0 => {
                Ok(
                    MultiplexedBigEndianSelectorIndex::M0(MultiplexedBigEndianSelectorM0 {
                        raw: self.raw,
                    }),
                )
            }
            1 => {
                Ok(
                    MultiplexedBigEndianSelectorIndex::M1(MultiplexedBigEndianSelectorM1 {
                        raw: self.raw,
                    }),
                )
            }
            index => {
                Err(CanError::InvalidMultiplexor {
                    message_id: MultiplexedBigEndian::MESSAGE_ID,
                    multiplexor: index.into(),
                })
            }
        }
    }
    /// Sets the value of `Selector`.
    #[inline(always)]
    fn set_selector(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=15_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexedBigEndian::MESSAGE_ID,
                signal: Some("Selector"),
            });
        }
        if !(0..=15).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexedBigEndian::MESSAGE_ID,
                signal: Some("Selector"),
            });
        }
        self.raw[0] = (self.raw[0] & 0x0f) | ((value << 4) & 0xf0);
        Ok(())
    }
    /// Sets the raw value of `Selector` to 0, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m0(
        &mut self,
        value: MultiplexedBigEndianSelectorM0,
    ) -> Result<(), CanError> {
        self.raw[1] = value.raw[1];
        self.raw[2] = (self.raw[2] & 0x0f) | (value.raw[2] & 0xf0);
        self.set_selector_raw_val(0);
        Ok(())
    }
    /// Sets the raw value of `Selector` to 1, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m1(
        &mut self,
        value: MultiplexedBigEndianSelectorM1,
    ) -> Result<(), CanError> {
        self.raw[1] = value.raw[1];
        self.raw[2] = (self.raw[2] & 0x0f) | (value.raw[2] & 0xf0);
        self.set_selector_raw_val(1);
        Ok(())
    }
    /// Returns the value of `Always`.
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn always(&self) -> u8 {
        self.always_raw_val()
    }
    /// Returns the raw value of `Always`.
    ///
    /// - Start bit: 3
    /// - Signal size: 4 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn always_raw_val(&self) -> u8 {
        self.raw[0] & 0x0f
    }
    /// Sets the raw value of `Always`.
    #[inline(always)]
    pub fn set_always_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0xf0) | (value & 0x0f);
    }
    /// Sets the value of `Always`.
    #[inline(always)]
    pub fn set_always(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=15_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexedBigEndian::MESSAGE_ID,
                signal: Some("Always"),
            });
        }
        if !(0..=15).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexedBigEndian::MESSAGE_ID,
                signal: Some("Always"),
            });
        }
        self.raw[0] = (self.raw[0] & 0xf0) | (value & 0x0f);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for MultiplexedBigEndian {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 3 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 3];
        raw.copy_from_slice(&payload[..3]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for MultiplexedBigEndian {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for MultiplexedBigEndian {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("MultiplexedBigEndian")
                .field("always", &self.always())
                .finish()
        } else {
            f.debug_tuple("MultiplexedBigEndian").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MultiplexedBigEndian {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "MultiplexedBigEndian {{ Always={:?} }}", self.always(),);
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for MultiplexedBigEndian {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        MultiplexedBigEndian::new(u.int_in_range(0..=15)?, u.int_in_range(0..=15)?)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for multiplexed signal MultiplexedBigEndian
#[derive(Clone, Copy)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum MultiplexedBigEndianSelectorIndex {
    M0(MultiplexedBigEndianSelectorM0),
    M1(MultiplexedBigEndianSelectorM1),
}
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Copy)]
pub struct MultiplexedBigEndianSelectorM0 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 3],
}
impl Default for MultiplexedBigEndianSelectorM0 {
    fn default() -> Self {
        Self::new()
    }
}
impl MultiplexedBigEndianSelectorM0 {
    pub fn new() -> Self {
        Self { raw: [0x00; 3] }
    }
    /// Returns the value of `Short`.
    ///
    /// - Min: 0
    /// - Max: 15
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn short(&self) -> u8 {
        self.short_raw_val()
    }
    /// Returns the raw value of `Short`.
    ///
    /// - Start bit: 15
    /// - Signal size: 4 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn short_raw_val(&self) -> u8 {
        self.raw[1] >> 4
    }
    /// Sets the raw value of `Short`.
    #[inline(always)]
    pub fn set_short_raw_val(&mut self, value: u8) {
        self.raw[1] = (self.raw[1] & 0x0f) | ((value << 4) & 0xf0);
    }
    /// Sets the value of `Short`.
    #[inline(always)]
    pub fn set_short(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=15_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexedBigEndian::MESSAGE_ID,
                signal: Some("Short"),
            });
        }
        if !(0..=15).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexedBigEndian::MESSAGE_ID,
                signal: Some("Short"),
            });
        }
        self.raw[1] = (self.raw[1] & 0x0f) | ((value << 4) & 0xf0);
        Ok(())
    }
}
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Copy)]
pub struct MultiplexedBigEndianSelectorM1 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 3],
}
impl Default for MultiplexedBigEndianSelectorM1 {
    fn default() -> Self {
        Self::new()
    }
}
impl MultiplexedBigEndianSelectorM1 {
    pub fn new() -> Self {
        Self { raw: [0x00; 3] }
    }
    /// Returns the value of `Long`.
    ///
    /// - Min: 0
    /// - Max: 4095
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn long(&self) -> u16 {
        self.long_raw_val()
    }
    /// Returns the raw value of `Long`.
    ///
    /// - Start bit: 15
    /// - Signal size: 12 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn long_raw_val(&self) -> u16 {
        (u16::from(self.raw[1]) << 4) | u16::from(self.raw[2] >> 4)
    }
    /// Sets the raw value of `Long`.
    #[inline(always)]
    pub fn set_long_raw_val(&mut self, value: u16) {
        self.raw[1] = (value >> 4).to_le_bytes()[0];
        self.raw[2] = (self.raw[2] & 0x0f) | ((value.to_le_bytes()[0] << 4) & 0xf0);
    }
    /// Sets the value of `Long`.
    #[inline(always)]
    pub fn set_long(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u16..=4095_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexedBigEndian::MESSAGE_ID,
                signal: Some("Long"),
            });
        }
        if !(0..=4095).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexedBigEndian::MESSAGE_ID,
                signal: Some("Long"),
            });
        }
        self.raw[1] = (value >> 4).to_le_bytes()[0];
        self.raw[2] = (self.raw[2] & 0x0f) | ((value.to_le_bytes()[0] << 4) & 0xf0);
        Ok(())
    }
}
/// MultiplexedCanFd
///
/// - Standard ID: 204 (0xcc)
/// - Size: 64 bytes
/// - Transmitter: SENSOR
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct MultiplexedCanFd {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 64],
}
impl MultiplexedCanFd {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0xcc).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 64;
    pub const SELECTOR_MIN: u8 = 0_u8;
    pub const SELECTOR_MAX: u8 = 255_u8;
    pub const LAST_MIN: u8 = 0_u8;
    pub const LAST_MAX: u8 = 255_u8;
    /// Constructs a new `MultiplexedCanFd` message from values.
    pub fn new(selector: u8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 64] };
        res.set_selector(selector)?;
        Ok(res)
    }
    /// Returns the raw `MultiplexedCanFd` message payload.
    pub fn raw(&self) -> &[u8; 64] {
        &self.raw
    }
    /// Returns the raw value of `Selector`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn selector_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `Selector`.
    #[allow(dead_code)]
    #[inline(always)]
    fn set_selector_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Selects the active multiplexed sub-message for `Selector`.
    pub fn selector_multiplexed(
        &self,
    ) -> Result<MultiplexedCanFdSelectorIndex, CanError> {
        match self.selector_raw_val() {
            1 => {
                Ok(
                    MultiplexedCanFdSelectorIndex::M1(MultiplexedCanFdSelectorM1 {
                        raw: self.raw,
                    }),
                )
            }
            index => {
                Err(CanError::InvalidMultiplexor {
                    message_id: MultiplexedCanFd::MESSAGE_ID,
                    multiplexor: index.into(),
                })
            }
        }
    }
    /// Sets the value of `Selector`.
    #[inline(always)]
    fn set_selector(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexedCanFd::MESSAGE_ID,
                signal: Some("Selector"),
            });
        }
        self.raw[0] = value;
        Ok(())
    }
    /// Sets the raw value of `Selector` to 1, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m1(&mut self, value: MultiplexedCanFdSelectorM1) -> Result<(), CanError> {
        self.raw[63] = value.raw[63];
        self.set_selector_raw_val(1);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for MultiplexedCanFd {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 64 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 64];
        raw.copy_from_slice(&payload[..64]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for MultiplexedCanFd {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for MultiplexedCanFd {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("MultiplexedCanFd").finish()
        } else {
            f.debug_tuple("MultiplexedCanFd").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MultiplexedCanFd {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "MultiplexedCanFd {{ }}",);
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for MultiplexedCanFd {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        MultiplexedCanFd::new(u.int_in_range(0..=255)?)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for multiplexed signal MultiplexedCanFd
#[derive(Clone, Copy)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum MultiplexedCanFdSelectorIndex {
    M1(MultiplexedCanFdSelectorM1),
}
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Copy)]
pub struct MultiplexedCanFdSelectorM1 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 64],
}
impl Default for MultiplexedCanFdSelectorM1 {
    fn default() -> Self {
        Self::new()
    }
}
impl MultiplexedCanFdSelectorM1 {
    pub fn new() -> Self {
        Self { raw: [0x00; 64] }
    }
    /// Returns the value of `Last`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn last(&self) -> u8 {
        self.last_raw_val()
    }
    /// Returns the raw value of `Last`.
    ///
    /// - Start bit: 504
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn last_raw_val(&self) -> u8 {
        self.raw[63]
    }
    /// Sets the raw value of `Last`.
    #[inline(always)]
    pub fn set_last_raw_val(&mut self, value: u8) {
        self.raw[63] = value;
    }
    /// Sets the value of `Last`.
    #[inline(always)]
    pub fn set_last(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexedCanFd::MESSAGE_ID,
                signal: Some("Last"),
            });
        }
        self.raw[63] = value;
        Ok(())
    }
}
/// MultiplexedLayouts
///
/// - Standard ID: 202 (0xca)
/// - Size: 4 bytes
/// - Transmitter: SENSOR
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct MultiplexedLayouts {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 4],
}
impl MultiplexedLayouts {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0xca).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 4;
    pub const SELECTOR_MIN: u8 = 0_u8;
    pub const SELECTOR_MAX: u8 = 15_u8;
    pub const ALWAYS_MIN: u8 = 0_u8;
    pub const ALWAYS_MAX: u8 = 255_u8;
    pub const SHORT_MIN: u8 = 0_u8;
    pub const SHORT_MAX: u8 = 255_u8;
    pub const LONG_MIN: u16 = 0_u16;
    pub const LONG_MAX: u16 = 65535_u16;
    pub const OVERLAPS_ALWAYS_MIN: u8 = 0_u8;
    pub const OVERLAPS_ALWAYS_MAX: u8 = 255_u8;
    /// Constructs a new `MultiplexedLayouts` message from values.
    pub fn new(selector: u8, always: u8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 4] };
        res.set_selector(selector)?;
        res.set_always(always)?;
        Ok(res)
    }
    /// Returns the raw `MultiplexedLayouts` message payload.
    pub fn raw(&self) -> &[u8; 4] {
        &self.raw
    }
    /// Returns the raw value of `Selector`.
    ///
    /// - Start bit: 0
    /// - Signal size: 4 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn selector_raw_val(&self) -> u8 {
        self.raw[0] & 0x0f
    }
    /// Sets the raw value of `Selector`.
    #[allow(dead_code)]
    #[inline(always)]
    fn set_selector_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0xf0) | (value & 0x0f);
    }
    /// Selects the active multiplexed sub-message for `Selector`.
    pub fn selector_multiplexed(
        &self,
    ) -> Result<MultiplexedLayoutsSelectorIndex, CanError> {
        match self.selector_raw_val() {
            0 => {
                Ok(
                    MultiplexedLayoutsSelectorIndex::M0(MultiplexedLayoutsSelectorM0 {
                        raw: self.raw,
                    }),
                )
            }
            1 => {
                Ok(
                    MultiplexedLayoutsSelectorIndex::M1(MultiplexedLayoutsSelectorM1 {
                        raw: self.raw,
                    }),
                )
            }
            2 => {
                Ok(
                    MultiplexedLayoutsSelectorIndex::M2(MultiplexedLayoutsSelectorM2 {
                        raw: self.raw,
                    }),
                )
            }
            index => {
                Err(CanError::InvalidMultiplexor {
                    message_id: MultiplexedLayouts::MESSAGE_ID,
                    multiplexor: index.into(),
                })
            }
        }
    }
    /// Sets the value of `Selector`.
    #[inline(always)]
    fn set_selector(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=15_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexedLayouts::MESSAGE_ID,
                signal: Some("Selector"),
            });
        }
        if !(0..=15).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexedLayouts::MESSAGE_ID,
                signal: Some("Selector"),
            });
        }
        self.raw[0] = (self.raw[0] & 0xf0) | (value & 0x0f);
        Ok(())
    }
    /// Sets the raw value of `Selector` to 0, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m0(
        &mut self,
        value: MultiplexedLayoutsSelectorM0,
    ) -> Result<(), CanError> {
        self.raw[1] = (self.raw[1] & 0x0f) | (value.raw[1] & 0xf0);
        self.raw[2] = value.raw[2];
        self.raw[3] = (self.raw[3] & 0xf0) | (value.raw[3] & 0x0f);
        self.set_selector_raw_val(0);
        Ok(())
    }
    /// Sets the raw value of `Selector` to 1, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m1(
        &mut self,
        value: MultiplexedLayoutsSelectorM1,
    ) -> Result<(), CanError> {
        self.raw[1] = (self.raw[1] & 0x0f) | (value.raw[1] & 0xf0);
        self.raw[2] = value.raw[2];
        self.raw[3] = (self.raw[3] & 0xf0) | (value.raw[3] & 0x0f);
        self.set_selector_raw_val(1);
        Ok(())
    }
    /// Sets the raw value of `Selector` to 2, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m2(
        &mut self,
        value: MultiplexedLayoutsSelectorM2,
    ) -> Result<(), CanError> {
        self.raw[1] = value.raw[1];
        self.raw[2] = value.raw[2];
        self.raw[3] = (self.raw[3] & 0xf0) | (value.raw[3] & 0x0f);
        self.set_selector_raw_val(2);
        Ok(())
    }
    /// Returns the value of `Always`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn always(&self) -> u8 {
        self.always_raw_val()
    }
    /// Returns the raw value of `Always`.
    ///
    /// - Start bit: 4
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn always_raw_val(&self) -> u8 {
        (self.raw[0] >> 4) | ((self.raw[1] & 0x0f) << 4)
    }
    /// Sets the raw value of `Always`.
    #[inline(always)]
    pub fn set_always_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0x0f) | ((value << 4) & 0xf0);
        self.raw[1] = (self.raw[1] & 0xf0) | ((value >> 4) & 0x0f);
    }
    /// Sets the value of `Always`.
    #[inline(always)]
    pub fn set_always(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexedLayouts::MESSAGE_ID,
                signal: Some("Always"),
            });
        }
        self.raw[0] = (self.raw[0] & 0x0f) | ((value << 4) & 0xf0);
        self.raw[1] = (self.raw[1] & 0xf0) | ((value >> 4) & 0x0f);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for MultiplexedLayouts {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 4 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 4];
        raw.copy_from_slice(&payload[..4]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for MultiplexedLayouts {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for MultiplexedLayouts {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("MultiplexedLayouts").field("always", &self.always()).finish()
        } else {
            f.debug_tuple("MultiplexedLayouts").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MultiplexedLayouts {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "MultiplexedLayouts {{ Always={:?} }}", self.always(),);
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for MultiplexedLayouts {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        MultiplexedLayouts::new(u.int_in_range(0..=15)?, u.int_in_range(0..=255)?)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for multiplexed signal MultiplexedLayouts
#[derive(Clone, Copy)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum MultiplexedLayoutsSelectorIndex {
    M0(MultiplexedLayoutsSelectorM0),
    M1(MultiplexedLayoutsSelectorM1),
    M2(MultiplexedLayoutsSelectorM2),
}
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Copy)]
pub struct MultiplexedLayoutsSelectorM0 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 4],
}
impl Default for MultiplexedLayoutsSelectorM0 {
    fn default() -> Self {
        Self::new()
    }
}
impl MultiplexedLayoutsSelectorM0 {
    pub fn new() -> Self {
        Self { raw: [0x00; 4] }
    }
    /// Returns the value of `Short`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn short(&self) -> u8 {
        self.short_raw_val()
    }
    /// Returns the raw value of `Short`.
    ///
    /// - Start bit: 12
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn short_raw_val(&self) -> u8 {
        (self.raw[1] >> 4) | ((self.raw[2] & 0x0f) << 4)
    }
    /// Sets the raw value of `Short`.
    #[inline(always)]
    pub fn set_short_raw_val(&mut self, value: u8) {
        self.raw[1] = (self.raw[1] & 0x0f) | ((value << 4) & 0xf0);
        self.raw[2] = (self.raw[2] & 0xf0) | ((value >> 4) & 0x0f);
    }
    /// Sets the value of `Short`.
    #[inline(always)]
    pub fn set_short(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexedLayouts::MESSAGE_ID,
                signal: Some("Short"),
            });
        }
        self.raw[1] = (self.raw[1] & 0x0f) | ((value << 4) & 0xf0);
        self.raw[2] = (self.raw[2] & 0xf0) | ((value >> 4) & 0x0f);
        Ok(())
    }
}
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Copy)]
pub struct MultiplexedLayoutsSelectorM1 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 4],
}
impl Default for MultiplexedLayoutsSelectorM1 {
    fn default() -> Self {
        Self::new()
    }
}
impl MultiplexedLayoutsSelectorM1 {
    pub fn new() -> Self {
        Self { raw: [0x00; 4] }
    }
    /// Returns the value of `Long`.
    ///
    /// - Min: 0
    /// - Max: 65535
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn long(&self) -> u16 {
        self.long_raw_val()
    }
    /// Returns the raw value of `Long`.
    ///
    /// - Start bit: 12
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn long_raw_val(&self) -> u16 {
        u16::from(self.raw[1] >> 4) | (u16::from(self.raw[2]) << 4)
            | (u16::from(self.raw[3] & 0x0f) << 12)
    }
    /// Sets the raw value of `Long`.
    #[inline(always)]
    pub fn set_long_raw_val(&mut self, value: u16) {
        self.raw[1] = (self.raw[1] & 0x0f) | ((value.to_le_bytes()[0] << 4) & 0xf0);
        self.raw[2] = (value >> 4).to_le_bytes()[0];
        self.raw[3] = (self.raw[3] & 0xf0) | ((value >> 12).to_le_bytes()[0] & 0x0f);
    }
    /// Sets the value of `Long`.
    #[inline(always)]
    pub fn set_long(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u16..=65535_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexedLayouts::MESSAGE_ID,
                signal: Some("Long"),
            });
        }
        self.raw[1] = (self.raw[1] & 0x0f) | ((value.to_le_bytes()[0] << 4) & 0xf0);
        self.raw[2] = (value >> 4).to_le_bytes()[0];
        self.raw[3] = (self.raw[3] & 0xf0) | ((value >> 12).to_le_bytes()[0] & 0x0f);
        Ok(())
    }
}
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Copy)]
pub struct MultiplexedLayoutsSelectorM2 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 4],
}
impl Default for MultiplexedLayoutsSelectorM2 {
    fn default() -> Self {
        Self::new()
    }
}
impl MultiplexedLayoutsSelectorM2 {
    pub fn new() -> Self {
        Self { raw: [0x00; 4] }
    }
    /// Returns the value of `OverlapsAlways`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn overlaps_always(&self) -> u8 {
        self.overlaps_always_raw_val()
    }
    /// Returns the raw value of `OverlapsAlways`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn overlaps_always_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `OverlapsAlways`.
    #[inline(always)]
    pub fn set_overlaps_always_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Sets the value of `OverlapsAlways`.
    #[inline(always)]
    pub fn set_overlaps_always(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexedLayouts::MESSAGE_ID,
                signal: Some("OverlapsAlways"),
            });
        }
        self.raw[1] = value;
        Ok(())
    }
}
/// IntegerFactorOffset
///
/// - Standard ID: 1337 (0x539)
/// - Size: 8 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct IntegerFactorOffset {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 8],
}
impl IntegerFactorOffset {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x539).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const BYTE_WITH_OFFSET_MIN: u16 = 1_u16;
    pub const BYTE_WITH_OFFSET_MAX: u16 = 256_u16;
    pub const BYTE_WITH_FACTOR_MIN: u16 = 0_u16;
    pub const BYTE_WITH_FACTOR_MAX: u16 = 1020_u16;
    pub const BYTE_WITH_BOTH_MIN: u16 = 16_u16;
    pub const BYTE_WITH_BOTH_MAX: u16 = 526_u16;
    pub const BYTE_WITH_NEGATIVE_OFFSET_MIN: i16 = 0_i16;
    pub const BYTE_WITH_NEGATIVE_OFFSET_MAX: i16 = 255_i16;
    pub const BYTE_WITH_NEGATIVE_MIN_MIN: i16 = -127_i16;
    pub const BYTE_WITH_NEGATIVE_MIN_MAX: i16 = 127_i16;
    /// Constructs a new `IntegerFactorOffset` message from values.
    pub fn new(
        byte_with_offset: u16,
        byte_with_factor: u16,
        byte_with_both: u16,
        byte_with_negative_offset: i16,
        byte_with_negative_min: i16,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_byte_with_offset(byte_with_offset)?;
        res.set_byte_with_factor(byte_with_factor)?;
        res.set_byte_with_both(byte_with_both)?;
        res.set_byte_with_negative_offset(byte_with_negative_offset)?;
        res.set_byte_with_negative_min(byte_with_negative_min)?;
        Ok(res)
    }
    /// Returns the raw `IntegerFactorOffset` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `ByteWithOffset`.
    ///
    /// - Min: 1
    /// - Max: 256
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 1
    #[inline(always)]
    pub fn byte_with_offset(&self) -> u16 {
        let signal = self.raw[0];
        let factor = 1;
        u16::from(signal).saturating_mul(factor).saturating_add(1)
    }
    /// Returns the raw value of `ByteWithOffset`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn byte_with_offset_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `ByteWithOffset`.
    #[inline(always)]
    pub fn set_byte_with_offset_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Sets the value of `ByteWithOffset`.
    #[inline(always)]
    pub fn set_byte_with_offset(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(1_u16..=256_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: IntegerFactorOffset::MESSAGE_ID,
                signal: Some("ByteWithOffset"),
            });
        }
        let factor = 1;
        let value = value
            .checked_sub(1)
            .and_then(|v| v.checked_div(factor))
            .filter(|v| (0..=255).contains(v))
            .ok_or(CanError::ParameterOutOfRange {
                message_id: IntegerFactorOffset::MESSAGE_ID,
                signal: Some("ByteWithOffset"),
            })?;
        let value = value as u8;
        self.raw[0] = value;
        Ok(())
    }
    /// Returns the value of `ByteWithFactor`.
    ///
    /// - Min: 0
    /// - Max: 1020
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 4
    /// - Offset: 0
    #[inline(always)]
    pub fn byte_with_factor(&self) -> u16 {
        let signal = self.raw[1];
        let factor = 4;
        u16::from(signal).saturating_mul(factor).saturating_add(0)
    }
    /// Returns the raw value of `ByteWithFactor`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn byte_with_factor_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `ByteWithFactor`.
    #[inline(always)]
    pub fn set_byte_with_factor_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Sets the value of `ByteWithFactor`.
    #[inline(always)]
    pub fn set_byte_with_factor(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u16..=1020_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: IntegerFactorOffset::MESSAGE_ID,
                signal: Some("ByteWithFactor"),
            });
        }
        let factor = 4;
        let value = value
            .checked_sub(0)
            .map(|v| {
                let round = (v % factor) >= 2;
                v / factor + u16::from(round)
            })
            .filter(|v| (0..=255).contains(v))
            .ok_or(CanError::ParameterOutOfRange {
                message_id: IntegerFactorOffset::MESSAGE_ID,
                signal: Some("ByteWithFactor"),
            })?;
        let value = value as u8;
        self.raw[1] = value;
        Ok(())
    }
    /// Returns the value of `ByteWithBoth`.
    ///
    /// - Min: 16
    /// - Max: 526
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 2
    /// - Offset: 16
    #[inline(always)]
    pub fn byte_with_both(&self) -> u16 {
        let signal = self.raw[2];
        let factor = 2;
        u16::from(signal).saturating_mul(factor).saturating_add(16)
    }
    /// Returns the raw value of `ByteWithBoth`.
    ///
    /// - Start bit: 16
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn byte_with_both_raw_val(&self) -> u8 {
        self.raw[2]
    }
    /// Sets the raw value of `ByteWithBoth`.
    #[inline(always)]
    pub fn set_byte_with_both_raw_val(&mut self, value: u8) {
        self.raw[2] = value;
    }
    /// Sets the value of `ByteWithBoth`.
    #[inline(always)]
    pub fn set_byte_with_both(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(16_u16..=526_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: IntegerFactorOffset::MESSAGE_ID,
                signal: Some("ByteWithBoth"),
            });
        }
        let factor = 2;
        let value = value
            .checked_sub(16)
            .map(|v| {
                let round = (v % factor) >= 1;
                v / factor + u16::from(round)
            })
            .filter(|v| (0..=255).contains(v))
            .ok_or(CanError::ParameterOutOfRange {
                message_id: IntegerFactorOffset::MESSAGE_ID,
                signal: Some("ByteWithBoth"),
            })?;
        let value = value as u8;
        self.raw[2] = value;
        Ok(())
    }
    /// Returns the value of `ByteWithNegativeOffset`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: -1
    #[inline(always)]
    pub fn byte_with_negative_offset(&self) -> i16 {
        let signal = self.raw[3];
        let factor = 1;
        i16::from(signal).saturating_mul(factor).saturating_sub(1)
    }
    /// Returns the raw value of `ByteWithNegativeOffset`.
    ///
    /// - Start bit: 24
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn byte_with_negative_offset_raw_val(&self) -> u8 {
        self.raw[3]
    }
    /// Sets the raw value of `ByteWithNegativeOffset`.
    #[inline(always)]
    pub fn set_byte_with_negative_offset_raw_val(&mut self, value: u8) {
        self.raw[3] = value;
    }
    /// Sets the value of `ByteWithNegativeOffset`.
    #[inline(always)]
    pub fn set_byte_with_negative_offset(&mut self, value: i16) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_i16..=255_i16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: IntegerFactorOffset::MESSAGE_ID,
                signal: Some("ByteWithNegativeOffset"),
            });
        }
        let factor = 1;
        let value = value
            .checked_add(1)
            .and_then(|v| v.checked_div(factor))
            .filter(|v| (0..=255).contains(v))
            .ok_or(CanError::ParameterOutOfRange {
                message_id: IntegerFactorOffset::MESSAGE_ID,
                signal: Some("ByteWithNegativeOffset"),
            })?;
        let value = value as u8;
        self.raw[3] = value;
        Ok(())
    }
    /// Returns the value of `ByteWithNegativeMin`.
    ///
    /// - Min: -127
    /// - Max: 127
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: -1
    #[inline(always)]
    pub fn byte_with_negative_min(&self) -> i16 {
        let signal = self.raw[4];
        let factor = 1;
        i16::from(signal).saturating_mul(factor).saturating_sub(1)
    }
    /// Returns the raw value of `ByteWithNegativeMin`.
    ///
    /// - Start bit: 32
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn byte_with_negative_min_raw_val(&self) -> u8 {
        self.raw[4]
    }
    /// Sets the raw value of `ByteWithNegativeMin`.
    #[inline(always)]
    pub fn set_byte_with_negative_min_raw_val(&mut self, value: u8) {
        self.raw[4] = value;
    }
    /// Sets the value of `ByteWithNegativeMin`.
    #[inline(always)]
    pub fn set_byte_with_negative_min(&mut self, value: i16) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(-127_i16..=127_i16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: IntegerFactorOffset::MESSAGE_ID,
                signal: Some("ByteWithNegativeMin"),
            });
        }
        let factor = 1;
        let value = value
            .checked_add(1)
            .and_then(|v| v.checked_div(factor))
            .filter(|v| (0..=255).contains(v))
            .ok_or(CanError::ParameterOutOfRange {
                message_id: IntegerFactorOffset::MESSAGE_ID,
                signal: Some("ByteWithNegativeMin"),
            })?;
        let value = value as u8;
        self.raw[4] = value;
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for IntegerFactorOffset {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for IntegerFactorOffset {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for IntegerFactorOffset {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("IntegerFactorOffset")
                .field("byte_with_offset", &self.byte_with_offset())
                .field("byte_with_factor", &self.byte_with_factor())
                .field("byte_with_both", &self.byte_with_both())
                .field("byte_with_negative_offset", &self.byte_with_negative_offset())
                .field("byte_with_negative_min", &self.byte_with_negative_min())
                .finish()
        } else {
            f.debug_tuple("IntegerFactorOffset").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for IntegerFactorOffset {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "IntegerFactorOffset {{ ByteWithOffset={:?} ByteWithFactor={:?} ByteWithBoth={:?} ByteWithNegativeOffset={:?} ByteWithNegativeMin={:?} }}",
            self.byte_with_offset(), self.byte_with_factor(), self.byte_with_both(), self
            .byte_with_negative_offset(), self.byte_with_negative_min(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for IntegerFactorOffset {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        IntegerFactorOffset::new(
                u.int_in_range(1..=256)?,
                u.int_in_range(0..=1020)?,
                u.int_in_range(16..=526)?,
                u.int_in_range(0..=254)?,
                u.int_in_range(-1..=127)?,
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// NegativeFactorTest
///
/// - Standard ID: 1344 (0x540)
/// - Size: 4 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct NegativeFactorTest {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 4],
}
impl NegativeFactorTest {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x540).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 4;
    pub const UNSIGNED_NEGATIVE_FACTOR_SIGNAL_MIN: i32 = -65535_i32;
    pub const UNSIGNED_NEGATIVE_FACTOR_SIGNAL_MAX: i32 = 0_i32;
    pub const WIDTH_MORE_THAN_MIN_MAX_MIN: i16 = -2_i16;
    pub const WIDTH_MORE_THAN_MIN_MAX_MAX: i16 = 2_i16;
    /// Constructs a new `NegativeFactorTest` message from values.
    pub fn new(
        unsigned_negative_factor_signal: i32,
        width_more_than_min_max: i16,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 4] };
        res.set_unsigned_negative_factor_signal(unsigned_negative_factor_signal)?;
        res.set_width_more_than_min_max(width_more_than_min_max)?;
        Ok(res)
    }
    /// Returns the raw `NegativeFactorTest` message payload.
    pub fn raw(&self) -> &[u8; 4] {
        &self.raw
    }
    /// Returns the value of `UnsignedNegativeFactorSignal`.
    ///
    /// - Min: -65535
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: -1
    /// - Offset: 0
    #[inline(always)]
    pub fn unsigned_negative_factor_signal(&self) -> i32 {
        let signal = u16::from(self.raw[0]) | (u16::from(self.raw[1]) << 8);
        let factor = -1;
        i32::from(signal).saturating_mul(factor).saturating_add(0)
    }
    /// Returns the raw value of `UnsignedNegativeFactorSignal`.
    ///
    /// - Start bit: 0
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn unsigned_negative_factor_signal_raw_val(&self) -> u16 {
        u16::from(self.raw[0]) | (u16::from(self.raw[1]) << 8)
    }
    /// Sets the raw value of `UnsignedNegativeFactorSignal`.
    #[inline(always)]
    pub fn set_unsigned_negative_factor_signal_raw_val(&mut self, value: u16) {
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `UnsignedNegativeFactorSignal`.
    #[inline(always)]
    pub fn set_unsigned_negative_factor_signal(
        &mut self,
        value: i32,
    ) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(-65535_i32..=0_i32).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: NegativeFactorTest::MESSAGE_ID,
                signal: Some("UnsignedNegativeFactorSignal"),
            });
        }
        let factor = -1;
        let value = value
            .checked_sub(0)
            .and_then(|v| v.checked_div(factor))
            .filter(|v| (0..=65535).contains(v))
            .ok_or(CanError::ParameterOutOfRange {
                message_id: NegativeFactorTest::MESSAGE_ID,
                signal: Some("UnsignedNegativeFactorSignal"),
            })?;
        let value = value as u16;
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `WidthMoreThanMinMax`.
    ///
    /// - Min: -2
    /// - Max: 2
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn width_more_than_min_max(&self) -> i16 {
        self.width_more_than_min_max_raw_val()
    }
    /// Returns the raw value of `WidthMoreThanMinMax`.
    ///
    /// - Start bit: 16
    /// - Signal size: 10 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn width_more_than_min_max_raw_val(&self) -> i16 {
        ((u16::from(self.raw[2]) | (u16::from(self.raw[3] & 0x03) << 8)).cast_signed()
            << 6) >> 6
    }
    /// Sets the raw value of `WidthMoreThanMinMax`.
    #[inline(always)]
    pub fn set_width_more_than_min_max_raw_val(&mut self, value: i16) {
        let value = u16::from_ne_bytes(value.to_ne_bytes());
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (self.raw[3] & 0xfc) | ((value >> 8).to_le_bytes()[0] & 0x03);
    }
    /// Sets the value of `WidthMoreThanMinMax`.
    #[inline(always)]
    pub fn set_width_more_than_min_max(&mut self, value: i16) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(-2_i16..=2_i16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: NegativeFactorTest::MESSAGE_ID,
                signal: Some("WidthMoreThanMinMax"),
            });
        }
        if !(-512..=511).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: NegativeFactorTest::MESSAGE_ID,
                signal: Some("WidthMoreThanMinMax"),
            });
        }
        let value = u16::from_ne_bytes(value.to_ne_bytes());
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (self.raw[3] & 0xfc) | ((value >> 8).to_le_bytes()[0] & 0x03);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for NegativeFactorTest {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 4 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 4];
        raw.copy_from_slice(&payload[..4]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for NegativeFactorTest {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for NegativeFactorTest {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("NegativeFactorTest")
                .field(
                    "unsigned_negative_factor_signal",
                    &self.unsigned_negative_factor_signal(),
                )
                .field("width_more_than_min_max", &self.width_more_than_min_max())
                .finish()
        } else {
            f.debug_tuple("NegativeFactorTest").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for NegativeFactorTest {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "NegativeFactorTest {{ UnsignedNegativeFactorSignal={:?} WidthMoreThanMinMax={:?} }}",
            self.unsigned_negative_factor_signal(), self.width_more_than_min_max(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for NegativeFactorTest {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        NegativeFactorTest::new(u.int_in_range(-65535..=0)?, u.int_in_range(-2..=2)?)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// ScaledSignals
///
/// - Standard ID: 1345 (0x541)
/// - Size: 2 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct ScaledSignals {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 2],
}
impl ScaledSignals {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x541).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 2;
    pub const STATE_MIN: f32 = -64_f32;
    pub const STATE_MAX: f32 = 63.5_f32;
    pub const NEGATED_MIN: i16 = -32768_i16;
    pub const NEGATED_MAX: i16 = 0_i16;
    /// Constructs a new `ScaledSignals` message from values.
    pub fn new(state: ScaledSignalsState, negated: i16) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 2] };
        res.set_state(state)?;
        res.set_negated(negated)?;
        Ok(res)
    }
    /// Returns the raw `ScaledSignals` message payload.
    pub fn raw(&self) -> &[u8; 2] {
        &self.raw
    }
    /// Returns the value of `State`.
    ///
    /// - Min: -64
    /// - Max: 63.5
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn state(&self) -> ScaledSignalsState {
        match self.state_raw_val() {
            -1 => ScaledSignalsState::Invalid,
            0 => ScaledSignalsState::Off,
            1 => ScaledSignalsState::On,
            _ => ScaledSignalsState::Other(self.state_phys_val()),
        }
    }
    /// Returns the physical value of `State`, even if the raw value has a description.
    ///
    /// - Factor: 0.5
    /// - Offset: 0
    #[inline(always)]
    pub fn state_phys_val(&self) -> f32 {
        let signal = self.raw[0].cast_signed();
        let factor = 0.5_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `State`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn state_raw_val(&self) -> i8 {
        self.raw[0].cast_signed()
    }
    /// Sets the raw value of `State`.
    #[inline(always)]
    pub fn set_state_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value;
    }
    /// Sets the value of `State`.
    #[inline(always)]
    pub fn set_state(&mut self, value: ScaledSignalsState) -> Result<(), CanError> {
        let value = match value {
            ScaledSignalsState::Invalid => -1,
            ScaledSignalsState::Off => 0,
            ScaledSignalsState::On => 1,
            ScaledSignalsState::Other(v) => return self.set_state_phys_val(v),
        };
        self.set_state_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `State`.
    #[inline(always)]
    pub fn set_state_phys_val(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(-64_f32..=63.5_f32).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: ScaledSignals::MESSAGE_ID,
                signal: Some("State"),
            });
        }
        let factor = 0.5_f32;
        let offset = 0_f32;
        let value = (value - offset) / factor;
        if !(value > -128.5_f32 && value < 127.5_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: ScaledSignals::MESSAGE_ID,
                signal: Some("State"),
            });
        }
        let value = (value + 0.49999997_f32.copysign(value)) as i8;
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value;
        Ok(())
    }
    /// Returns the value of `Negated`.
    ///
    /// - Min: -32768
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: -1
    /// - Offset: 0
    #[inline(always)]
    pub fn negated(&self) -> i16 {
        let signal = self.raw[1];
        let factor = -1;
        i16::from(signal).saturating_mul(factor).saturating_add(0)
    }
    /// Returns the raw value of `Negated`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn negated_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `Negated`.
    #[inline(always)]
    pub fn set_negated_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Sets the value of `Negated`.
    #[inline(always)]
    pub fn set_negated(&mut self, value: i16) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(-32768_i16..=0_i16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: ScaledSignals::MESSAGE_ID,
                signal: Some("Negated"),
            });
        }
        let factor = -1;
        let value = value
            .checked_sub(0)
            .and_then(|v| v.checked_div(factor))
            .filter(|v| (0..=255).contains(v))
            .ok_or(CanError::ParameterOutOfRange {
                message_id: ScaledSignals::MESSAGE_ID,
                signal: Some("Negated"),
            })?;
        let value = value as u8;
        self.raw[1] = value;
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for ScaledSignals {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 2 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 2];
        raw.copy_from_slice(&payload[..2]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for ScaledSignals {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for ScaledSignals {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("ScaledSignals")
                .field("state", &self.state())
                .field("negated", &self.negated())
                .finish()
        } else {
            f.debug_tuple("ScaledSignals").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for ScaledSignals {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f, "ScaledSignals {{ State={:?} Negated={:?} }}", self.state(), self
            .negated(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for ScaledSignals {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        ScaledSignals::new(
                ScaledSignalsState::Other(u.float_in_range(-64_f32..=63.5_f32)?),
                u.int_in_range(-255..=0)?,
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for State
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum ScaledSignalsState {
    Invalid,
    Off,
    On,
    /// The physical value, if the raw value has no description.
    Other(f32),
}
impl ScaledSignalsState {
    /// Returns the physical value of `State`.
    pub fn phys_val(self) -> f32 {
        let signal: i8 = match self {
            ScaledSignalsState::Invalid => -1,
            ScaledSignalsState::Off => 0,
            ScaledSignalsState::On => 1,
            ScaledSignalsState::Other(x) => return x,
        };
        let factor = 0.5_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
}
/// RangesWiderThanSignals
///
/// - Standard ID: 1346 (0x542)
/// - Size: 16 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct RangesWiderThanSignals {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 16],
}
impl RangesWiderThanSignals {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x542).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 16;
    pub const PLAIN_MIN: u16 = 0_u16;
    pub const PLAIN_MAX: u16 = 65535_u16;
    pub const NEGATED_MIN: i16 = -32768_i16;
    pub const NEGATED_MAX: i16 = 0_i16;
    pub const HALF_MIN: f32 = -10000_f32;
    pub const HALF_MAX: f32 = 10000_f32;
    pub const TENTH_MIN: f64 = 0_f64;
    pub const TENTH_MAX: f64 = 26843545.5_f64;
    pub const MIRRORED_MIN: i8 = -128_i8;
    pub const MIRRORED_MAX: i8 = 127_i8;
    /// Constructs a new `RangesWiderThanSignals` message from values.
    pub fn new(
        plain: u16,
        negated: i16,
        half: f32,
        tenth: f64,
        mirrored: i8,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 16] };
        res.set_plain(plain)?;
        res.set_negated(negated)?;
        res.set_half(half)?;
        res.set_tenth(tenth)?;
        res.set_mirrored(mirrored)?;
        Ok(res)
    }
    /// Returns the raw `RangesWiderThanSignals` message payload.
    pub fn raw(&self) -> &[u8; 16] {
        &self.raw
    }
    /// Returns the value of `Plain`.
    ///
    /// - Min: 0
    /// - Max: 65535
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn plain(&self) -> u16 {
        self.plain_raw_val()
    }
    /// Returns the raw value of `Plain`.
    ///
    /// - Start bit: 0
    /// - Signal size: 12 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn plain_raw_val(&self) -> u16 {
        u16::from(self.raw[0]) | (u16::from(self.raw[1] & 0x0f) << 8)
    }
    /// Sets the raw value of `Plain`.
    #[inline(always)]
    pub fn set_plain_raw_val(&mut self, value: u16) {
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (self.raw[1] & 0xf0) | ((value >> 8).to_le_bytes()[0] & 0x0f);
    }
    /// Sets the value of `Plain`.
    #[inline(always)]
    pub fn set_plain(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u16..=65535_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: RangesWiderThanSignals::MESSAGE_ID,
                signal: Some("Plain"),
            });
        }
        if !(0..=4095).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: RangesWiderThanSignals::MESSAGE_ID,
                signal: Some("Plain"),
            });
        }
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (self.raw[1] & 0xf0) | ((value >> 8).to_le_bytes()[0] & 0x0f);
        Ok(())
    }
    /// Returns the value of `Negated`.
    ///
    /// - Min: -32768
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: -1
    /// - Offset: 0
    #[inline(always)]
    pub fn negated(&self) -> i16 {
        let signal = (self.raw[1] >> 4) | ((self.raw[2] & 0x0f) << 4);
        let factor = -1;
        i16::from(signal).saturating_mul(factor).saturating_add(0)
    }
    /// Returns the raw value of `Negated`.
    ///
    /// - Start bit: 12
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn negated_raw_val(&self) -> u8 {
        (self.raw[1] >> 4) | ((self.raw[2] & 0x0f) << 4)
    }
    /// Sets the raw value of `Negated`.
    #[inline(always)]
    pub fn set_negated_raw_val(&mut self, value: u8) {
        self.raw[1] = (self.raw[1] & 0x0f) | ((value << 4) & 0xf0);
        self.raw[2] = (self.raw[2] & 0xf0) | ((value >> 4) & 0x0f);
    }
    /// Sets the value of `Negated`.
    #[inline(always)]
    pub fn set_negated(&mut self, value: i16) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(-32768_i16..=0_i16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: RangesWiderThanSignals::MESSAGE_ID,
                signal: Some("Negated"),
            });
        }
        let factor = -1;
        let value = value
            .checked_sub(0)
            .and_then(|v| v.checked_div(factor))
            .filter(|v| (0..=255).contains(v))
            .ok_or(CanError::ParameterOutOfRange {
                message_id: RangesWiderThanSignals::MESSAGE_ID,
                signal: Some("Negated"),
            })?;
        let value = value as u8;
        self.raw[1] = (self.raw[1] & 0x0f) | ((value << 4) & 0xf0);
        self.raw[2] = (self.raw[2] & 0xf0) | ((value >> 4) & 0x0f);
        Ok(())
    }
    /// Returns the value of `Half`.
    ///
    /// - Min: -10000
    /// - Max: 10000
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 0.5
    /// - Offset: 0
    #[inline(always)]
    pub fn half(&self) -> f32 {
        let signal = ((u16::from(self.raw[2] >> 4) | (u16::from(self.raw[3]) << 4))
            .cast_signed() << 4) >> 4;
        let factor = 0.5_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `Half`.
    ///
    /// - Start bit: 20
    /// - Signal size: 12 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn half_raw_val(&self) -> i16 {
        ((u16::from(self.raw[2] >> 4) | (u16::from(self.raw[3]) << 4)).cast_signed()
            << 4) >> 4
    }
    /// Sets the raw value of `Half`.
    #[inline(always)]
    pub fn set_half_raw_val(&mut self, value: i16) {
        let value = u16::from_ne_bytes(value.to_ne_bytes());
        self.raw[2] = (self.raw[2] & 0x0f) | ((value.to_le_bytes()[0] << 4) & 0xf0);
        self.raw[3] = (value >> 4).to_le_bytes()[0];
    }
    /// Sets the value of `Half`.
    #[inline(always)]
    pub fn set_half(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(-10000_f32..=10000_f32).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: RangesWiderThanSignals::MESSAGE_ID,
                signal: Some("Half"),
            });
        }
        let factor = 0.5_f32;
        let offset = 0_f32;
        let value = (value - offset) / factor;
        if !(value > -2048.5_f32 && value < 2047.5_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: RangesWiderThanSignals::MESSAGE_ID,
                signal: Some("Half"),
            });
        }
        let value = (value + 0.49999997_f32.copysign(value)) as i16;
        let value = value.clamp(-2048, 2047);
        let value = u16::from_ne_bytes(value.to_ne_bytes());
        self.raw[2] = (self.raw[2] & 0x0f) | ((value.to_le_bytes()[0] << 4) & 0xf0);
        self.raw[3] = (value >> 4).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `Tenth`.
    ///
    /// - Min: 0
    /// - Max: 26843545.5
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 0.1
    /// - Offset: 0
    #[inline(always)]
    pub fn tenth(&self) -> f64 {
        let signal = u32::from(self.raw[4]) | (u32::from(self.raw[5]) << 8)
            | (u32::from(self.raw[6]) << 16) | (u32::from(self.raw[7] & 0x0f) << 24);
        let factor = 0.1_f64;
        let offset = 0_f64;
        (signal as f64) * factor + offset
    }
    /// Returns the raw value of `Tenth`.
    ///
    /// - Start bit: 32
    /// - Signal size: 28 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn tenth_raw_val(&self) -> u32 {
        u32::from(self.raw[4]) | (u32::from(self.raw[5]) << 8)
            | (u32::from(self.raw[6]) << 16) | (u32::from(self.raw[7] & 0x0f) << 24)
    }
    /// Sets the raw value of `Tenth`.
    #[inline(always)]
    pub fn set_tenth_raw_val(&mut self, value: u32) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        self.raw[6] = (value >> 16).to_le_bytes()[0];
        self.raw[7] = (self.raw[7] & 0xf0) | ((value >> 24).to_le_bytes()[0] & 0x0f);
    }
    /// Sets the value of `Tenth`.
    #[inline(always)]
    pub fn set_tenth(&mut self, value: f64) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_f64..=26843545.5_f64).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: RangesWiderThanSignals::MESSAGE_ID,
                signal: Some("Tenth"),
            });
        }
        let factor = 0.1_f64;
        let offset = 0_f64;
        let value = (value - offset) / factor;
        if !(value > -0.5_f64 && value < 268435455.5_f64) {
            return Err(CanError::ParameterOutOfRange {
                message_id: RangesWiderThanSignals::MESSAGE_ID,
                signal: Some("Tenth"),
            });
        }
        let value = (value + 0.49999999999999994_f64) as u32;
        let value = value.clamp(0, 268435455);
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        self.raw[6] = (value >> 16).to_le_bytes()[0];
        self.raw[7] = (self.raw[7] & 0xf0) | ((value >> 24).to_le_bytes()[0] & 0x0f);
        Ok(())
    }
    /// Returns the value of `Mirrored`.
    ///
    /// - Min: -128
    /// - Max: 127
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: -1
    /// - Offset: 127
    #[inline(always)]
    pub fn mirrored(&self) -> i8 {
        let signal = self.raw[8];
        let factor = -1;
        (i16::from(signal).saturating_mul(factor).saturating_add(127)) as i8
    }
    /// Returns the raw value of `Mirrored`.
    ///
    /// - Start bit: 64
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn mirrored_raw_val(&self) -> u8 {
        self.raw[8]
    }
    /// Sets the raw value of `Mirrored`.
    #[inline(always)]
    pub fn set_mirrored_raw_val(&mut self, value: u8) {
        self.raw[8] = value;
    }
    /// Sets the value of `Mirrored`.
    #[inline(always)]
    pub fn set_mirrored(&mut self, value: i8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(-128_i8..=127_i8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: RangesWiderThanSignals::MESSAGE_ID,
                signal: Some("Mirrored"),
            });
        }
        let value = i16::from(value);
        let factor = -1;
        let value = value
            .checked_sub(127)
            .and_then(|v| v.checked_div(factor))
            .filter(|v| (0..=255).contains(v))
            .ok_or(CanError::ParameterOutOfRange {
                message_id: RangesWiderThanSignals::MESSAGE_ID,
                signal: Some("Mirrored"),
            })?;
        let value = value as u8;
        self.raw[8] = value;
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for RangesWiderThanSignals {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 16 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 16];
        raw.copy_from_slice(&payload[..16]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for RangesWiderThanSignals {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for RangesWiderThanSignals {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("RangesWiderThanSignals")
                .field("plain", &self.plain())
                .field("negated", &self.negated())
                .field("half", &self.half())
                .field("tenth", &self.tenth())
                .field("mirrored", &self.mirrored())
                .finish()
        } else {
            f.debug_tuple("RangesWiderThanSignals").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for RangesWiderThanSignals {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "RangesWiderThanSignals {{ Plain={:?} Negated={:?} Half={:?} Tenth={:?} Mirrored={:?} }}",
            self.plain(), self.negated(), self.half(), self.tenth(), self.mirrored(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for RangesWiderThanSignals {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        RangesWiderThanSignals::new(
                u.int_in_range(0..=4095)?,
                u.int_in_range(-255..=0)?,
                u.float_in_range(-1024_f32..=1023.5_f32)?,
                u.float_in_range(0_f64..=26843545.5_f64)?,
                u.int_in_range(-128..=127)?,
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// NarrowPhysicalTypes
///
/// - Standard ID: 1347 (0x543)
/// - Size: 3 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct NarrowPhysicalTypes {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 3],
}
impl NarrowPhysicalTypes {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x543).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 3;
    pub const MIRRORED_MIN: i8 = -128_i8;
    pub const MIRRORED_MAX: i8 = 127_i8;
    pub const CENTERED_MIN: i8 = -128_i8;
    pub const CENTERED_MAX: i8 = 127_i8;
    pub const STEEP_MIN: i16 = -30000_i16;
    pub const STEEP_MAX: i16 = 21000_i16;
    /// Constructs a new `NarrowPhysicalTypes` message from values.
    pub fn new(mirrored: i8, centered: i8, steep: i16) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 3] };
        res.set_mirrored(mirrored)?;
        res.set_centered(centered)?;
        res.set_steep(steep)?;
        Ok(res)
    }
    /// Returns the raw `NarrowPhysicalTypes` message payload.
    pub fn raw(&self) -> &[u8; 3] {
        &self.raw
    }
    /// Returns the value of `Mirrored`.
    ///
    /// - Min: -128
    /// - Max: 127
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: -1
    /// - Offset: 127
    #[inline(always)]
    pub fn mirrored(&self) -> i8 {
        let signal = self.raw[0];
        let factor = -1;
        (i16::from(signal).saturating_mul(factor).saturating_add(127)) as i8
    }
    /// Returns the raw value of `Mirrored`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn mirrored_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `Mirrored`.
    #[inline(always)]
    pub fn set_mirrored_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Sets the value of `Mirrored`.
    #[inline(always)]
    pub fn set_mirrored(&mut self, value: i8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(-128_i8..=127_i8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: NarrowPhysicalTypes::MESSAGE_ID,
                signal: Some("Mirrored"),
            });
        }
        let value = i16::from(value);
        let factor = -1;
        let value = value
            .checked_sub(127)
            .and_then(|v| v.checked_div(factor))
            .filter(|v| (0..=255).contains(v))
            .ok_or(CanError::ParameterOutOfRange {
                message_id: NarrowPhysicalTypes::MESSAGE_ID,
                signal: Some("Mirrored"),
            })?;
        let value = value as u8;
        self.raw[0] = value;
        Ok(())
    }
    /// Returns the value of `Centered`.
    ///
    /// - Min: -128
    /// - Max: 127
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: -128
    #[inline(always)]
    pub fn centered(&self) -> i8 {
        let signal = self.raw[1];
        let factor = 1;
        (i16::from(signal).saturating_mul(factor).saturating_sub(128)) as i8
    }
    /// Returns the raw value of `Centered`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn centered_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `Centered`.
    #[inline(always)]
    pub fn set_centered_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Sets the value of `Centered`.
    #[inline(always)]
    pub fn set_centered(&mut self, value: i8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(-128_i8..=127_i8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: NarrowPhysicalTypes::MESSAGE_ID,
                signal: Some("Centered"),
            });
        }
        let value = i16::from(value);
        let factor = 1;
        let value = value
            .checked_add(128)
            .and_then(|v| v.checked_div(factor))
            .filter(|v| (0..=255).contains(v))
            .ok_or(CanError::ParameterOutOfRange {
                message_id: NarrowPhysicalTypes::MESSAGE_ID,
                signal: Some("Centered"),
            })?;
        let value = value as u8;
        self.raw[1] = value;
        Ok(())
    }
    /// Returns the value of `Steep`.
    ///
    /// - Min: -30000
    /// - Max: 21000
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 200
    /// - Offset: -30000
    #[inline(always)]
    pub fn steep(&self) -> i16 {
        let signal = self.raw[2];
        let factor = 200;
        (i32::from(signal).saturating_mul(factor).saturating_sub(30000)) as i16
    }
    /// Returns the raw value of `Steep`.
    ///
    /// - Start bit: 16
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn steep_raw_val(&self) -> u8 {
        self.raw[2]
    }
    /// Sets the raw value of `Steep`.
    #[inline(always)]
    pub fn set_steep_raw_val(&mut self, value: u8) {
        self.raw[2] = value;
    }
    /// Sets the value of `Steep`.
    #[inline(always)]
    pub fn set_steep(&mut self, value: i16) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(-30000_i16..=21000_i16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: NarrowPhysicalTypes::MESSAGE_ID,
                signal: Some("Steep"),
            });
        }
        let value = i32::from(value);
        let factor = 200;
        let value = value
            .checked_add(30000)
            .map(|v| {
                let round = (v % factor).unsigned_abs() >= 100;
                v / factor + i32::from(round) * v.signum()
            })
            .filter(|v| (0..=255).contains(v))
            .ok_or(CanError::ParameterOutOfRange {
                message_id: NarrowPhysicalTypes::MESSAGE_ID,
                signal: Some("Steep"),
            })?;
        let value = value as u8;
        self.raw[2] = value;
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for NarrowPhysicalTypes {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 3 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 3];
        raw.copy_from_slice(&payload[..3]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for NarrowPhysicalTypes {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for NarrowPhysicalTypes {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("NarrowPhysicalTypes")
                .field("mirrored", &self.mirrored())
                .field("centered", &self.centered())
                .field("steep", &self.steep())
                .finish()
        } else {
            f.debug_tuple("NarrowPhysicalTypes").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for NarrowPhysicalTypes {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f, "NarrowPhysicalTypes {{ Mirrored={:?} Centered={:?} Steep={:?} }}", self
            .mirrored(), self.centered(), self.steep(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for NarrowPhysicalTypes {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        NarrowPhysicalTypes::new(
                u.int_in_range(-128..=127)?,
                u.int_in_range(-128..=127)?,
                u.int_in_range(-30000..=21000)?,
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// RoundedLimits
///
/// - Standard ID: 1348 (0x544)
/// - Size: 16 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct RoundedLimits {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 16],
}
impl RoundedLimits {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x544).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 16;
    pub const WIDE_MIN: u64 = 0_u64;
    pub const WIDE_MAX: u64 = 18446744073709551615_u64;
    pub const WIDE_SIGNED_MIN: i64 = -9223372036854775808_i64;
    pub const WIDE_SIGNED_MAX: i64 = 9223372036854775807_i64;
    /// Constructs a new `RoundedLimits` message from values.
    pub fn new(wide: u64, wide_signed: i64) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 16] };
        res.set_wide(wide)?;
        res.set_wide_signed(wide_signed)?;
        Ok(res)
    }
    /// Returns the raw `RoundedLimits` message payload.
    pub fn raw(&self) -> &[u8; 16] {
        &self.raw
    }
    /// Returns the value of `Wide`.
    ///
    /// - Min: 0
    /// - Max: 18446744073709600000
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn wide(&self) -> u64 {
        self.wide_raw_val()
    }
    /// Returns the raw value of `Wide`.
    ///
    /// - Start bit: 0
    /// - Signal size: 64 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn wide_raw_val(&self) -> u64 {
        u64::from(self.raw[0]) | (u64::from(self.raw[1]) << 8)
            | (u64::from(self.raw[2]) << 16) | (u64::from(self.raw[3]) << 24)
            | (u64::from(self.raw[4]) << 32) | (u64::from(self.raw[5]) << 40)
            | (u64::from(self.raw[6]) << 48) | (u64::from(self.raw[7]) << 56)
    }
    /// Sets the raw value of `Wide`.
    #[inline(always)]
    pub fn set_wide_raw_val(&mut self, value: u64) {
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
        self.raw[2] = (value >> 16).to_le_bytes()[0];
        self.raw[3] = (value >> 24).to_le_bytes()[0];
        self.raw[4] = (value >> 32).to_le_bytes()[0];
        self.raw[5] = (value >> 40).to_le_bytes()[0];
        self.raw[6] = (value >> 48).to_le_bytes()[0];
        self.raw[7] = (value >> 56).to_le_bytes()[0];
    }
    /// Sets the value of `Wide`.
    #[inline(always)]
    pub fn set_wide(&mut self, value: u64) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u64..=18446744073709551615_u64).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: RoundedLimits::MESSAGE_ID,
                signal: Some("Wide"),
            });
        }
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
        self.raw[2] = (value >> 16).to_le_bytes()[0];
        self.raw[3] = (value >> 24).to_le_bytes()[0];
        self.raw[4] = (value >> 32).to_le_bytes()[0];
        self.raw[5] = (value >> 40).to_le_bytes()[0];
        self.raw[6] = (value >> 48).to_le_bytes()[0];
        self.raw[7] = (value >> 56).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `WideSigned`.
    ///
    /// - Min: -9223372036854780000
    /// - Max: 9223372036854780000
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn wide_signed(&self) -> i64 {
        self.wide_signed_raw_val()
    }
    /// Returns the raw value of `WideSigned`.
    ///
    /// - Start bit: 64
    /// - Signal size: 64 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn wide_signed_raw_val(&self) -> i64 {
        (u64::from(self.raw[8]) | (u64::from(self.raw[9]) << 8)
            | (u64::from(self.raw[10]) << 16) | (u64::from(self.raw[11]) << 24)
            | (u64::from(self.raw[12]) << 32) | (u64::from(self.raw[13]) << 40)
            | (u64::from(self.raw[14]) << 48) | (u64::from(self.raw[15]) << 56))
            .cast_signed()
    }
    /// Sets the raw value of `WideSigned`.
    #[inline(always)]
    pub fn set_wide_signed_raw_val(&mut self, value: i64) {
        let value = u64::from_ne_bytes(value.to_ne_bytes());
        self.raw[8] = value.to_le_bytes()[0];
        self.raw[9] = (value >> 8).to_le_bytes()[0];
        self.raw[10] = (value >> 16).to_le_bytes()[0];
        self.raw[11] = (value >> 24).to_le_bytes()[0];
        self.raw[12] = (value >> 32).to_le_bytes()[0];
        self.raw[13] = (value >> 40).to_le_bytes()[0];
        self.raw[14] = (value >> 48).to_le_bytes()[0];
        self.raw[15] = (value >> 56).to_le_bytes()[0];
    }
    /// Sets the value of `WideSigned`.
    #[inline(always)]
    pub fn set_wide_signed(&mut self, value: i64) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(-9223372036854775808_i64..=9223372036854775807_i64).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: RoundedLimits::MESSAGE_ID,
                signal: Some("WideSigned"),
            });
        }
        let value = u64::from_ne_bytes(value.to_ne_bytes());
        self.raw[8] = value.to_le_bytes()[0];
        self.raw[9] = (value >> 8).to_le_bytes()[0];
        self.raw[10] = (value >> 16).to_le_bytes()[0];
        self.raw[11] = (value >> 24).to_le_bytes()[0];
        self.raw[12] = (value >> 32).to_le_bytes()[0];
        self.raw[13] = (value >> 40).to_le_bytes()[0];
        self.raw[14] = (value >> 48).to_le_bytes()[0];
        self.raw[15] = (value >> 56).to_le_bytes()[0];
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for RoundedLimits {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 16 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 16];
        raw.copy_from_slice(&payload[..16]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for RoundedLimits {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for RoundedLimits {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("RoundedLimits")
                .field("wide", &self.wide())
                .field("wide_signed", &self.wide_signed())
                .finish()
        } else {
            f.debug_tuple("RoundedLimits").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for RoundedLimits {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f, "RoundedLimits {{ Wide={:?} WideSigned={:?} }}", self.wide(), self
            .wide_signed(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for RoundedLimits {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        RoundedLimits::new(
                u.int_in_range(0..=18446744073709551615)?,
                u.int_in_range(-9223372036854775808..=9223372036854775807)?,
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// LargeOffsets
///
/// - Standard ID: 1349 (0x545)
/// - Size: 6 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct LargeOffsets {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 6],
}
impl LargeOffsets {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x545).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 6;
    pub const HALF_MIN: f64 = 16777216_f64;
    pub const HALF_MAX: f64 = 16777344_f64;
    pub const WIDE_MIN: u128 = 0_u128;
    pub const WIDE_MAX: u128 = 36893488147419103232_u128;
    pub const WIDE_NEGATED_MIN: u128 = 0_u128;
    pub const WIDE_NEGATED_MAX: u128 = 36893488147419103232_u128;
    /// Constructs a new `LargeOffsets` message from values.
    pub fn new(half: f64, wide: u128, wide_negated: u128) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 6] };
        res.set_half(half)?;
        res.set_wide(wide)?;
        res.set_wide_negated(wide_negated)?;
        Ok(res)
    }
    /// Returns the raw `LargeOffsets` message payload.
    pub fn raw(&self) -> &[u8; 6] {
        &self.raw
    }
    /// Returns the value of `Half`.
    ///
    /// - Min: 16777216
    /// - Max: 16777344
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 0.5
    /// - Offset: 16777216
    #[inline(always)]
    pub fn half(&self) -> f64 {
        let signal = self.raw[0];
        let factor = 0.5_f64;
        let offset = 16777216_f64;
        (signal as f64) * factor + offset
    }
    /// Returns the raw value of `Half`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn half_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `Half`.
    #[inline(always)]
    pub fn set_half_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Sets the value of `Half`.
    #[inline(always)]
    pub fn set_half(&mut self, value: f64) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(16777216_f64..=16777344_f64).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: LargeOffsets::MESSAGE_ID,
                signal: Some("Half"),
            });
        }
        let factor = 0.5_f64;
        let offset = 16777216_f64;
        let value = (value - offset) / factor;
        if !(value > -0.5_f64 && value < 255.5_f64) {
            return Err(CanError::ParameterOutOfRange {
                message_id: LargeOffsets::MESSAGE_ID,
                signal: Some("Half"),
            });
        }
        let value = (value + 0.49999999999999994_f64) as u8;
        self.raw[0] = value;
        Ok(())
    }
    /// Returns the value of `Wide`.
    ///
    /// - Min: 0
    /// - Max: 36893488147419103000
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 18446744073709552000
    #[inline(always)]
    pub fn wide(&self) -> u128 {
        let signal = self.raw[1];
        let factor = 1;
        u128::from(signal).saturating_mul(factor).saturating_add(18446744073709551616)
    }
    /// Returns the raw value of `Wide`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn wide_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `Wide`.
    #[inline(always)]
    pub fn set_wide_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Sets the value of `Wide`.
    #[inline(always)]
    pub fn set_wide(&mut self, value: u128) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u128..=36893488147419103232_u128).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: LargeOffsets::MESSAGE_ID,
                signal: Some("Wide"),
            });
        }
        let factor = 1;
        let value = value
            .checked_sub(18446744073709551616)
            .and_then(|v| v.checked_div(factor))
            .filter(|v| (0..=255).contains(v))
            .ok_or(CanError::ParameterOutOfRange {
                message_id: LargeOffsets::MESSAGE_ID,
                signal: Some("Wide"),
            })?;
        let value = value as u8;
        self.raw[1] = value;
        Ok(())
    }
    /// Returns the value of `WideNegated`.
    ///
    /// - Min: 0
    /// - Max: 36893488147419103000
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: -4294967297
    /// - Offset: 9223372036854776000
    #[inline(always)]
    pub fn wide_negated(&self) -> u128 {
        let signal = (u32::from(self.raw[2]) | (u32::from(self.raw[3]) << 8)
            | (u32::from(self.raw[4]) << 16) | (u32::from(self.raw[5]) << 24))
            .cast_signed();
        let factor = -4294967297;
        (i128::from(signal).saturating_mul(factor).saturating_add(9223372036854775808))
            as u128
    }
    /// Returns the raw value of `WideNegated`.
    ///
    /// - Start bit: 16
    /// - Signal size: 32 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn wide_negated_raw_val(&self) -> i32 {
        (u32::from(self.raw[2]) | (u32::from(self.raw[3]) << 8)
            | (u32::from(self.raw[4]) << 16) | (u32::from(self.raw[5]) << 24))
            .cast_signed()
    }
    /// Sets the raw value of `WideNegated`.
    #[inline(always)]
    pub fn set_wide_negated_raw_val(&mut self, value: i32) {
        let value = u32::from_ne_bytes(value.to_ne_bytes());
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        self.raw[4] = (value >> 16).to_le_bytes()[0];
        self.raw[5] = (value >> 24).to_le_bytes()[0];
    }
    /// Sets the value of `WideNegated`.
    #[inline(always)]
    pub fn set_wide_negated(&mut self, value: u128) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u128..=36893488147419103232_u128).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: LargeOffsets::MESSAGE_ID,
                signal: Some("WideNegated"),
            });
        }
        let value = i128::try_from(value)
            .map_err(|_| CanError::ParameterOutOfRange {
                message_id: LargeOffsets::MESSAGE_ID,
                signal: Some("WideNegated"),
            })?;
        let factor = -4294967297;
        let value = value
            .checked_sub(9223372036854775808)
            .map(|v| {
                let round = (v % factor).unsigned_abs() >= 2147483649;
                v / factor - i128::from(round) * v.signum()
            })
            .filter(|v| (-2147483648..=2147483647).contains(v))
            .ok_or(CanError::ParameterOutOfRange {
                message_id: LargeOffsets::MESSAGE_ID,
                signal: Some("WideNegated"),
            })?;
        let value = value as i32;
        let value = u32::from_ne_bytes(value.to_ne_bytes());
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        self.raw[4] = (value >> 16).to_le_bytes()[0];
        self.raw[5] = (value >> 24).to_le_bytes()[0];
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for LargeOffsets {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 6 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 6];
        raw.copy_from_slice(&payload[..6]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for LargeOffsets {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for LargeOffsets {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("LargeOffsets")
                .field("half", &self.half())
                .field("wide", &self.wide())
                .field("wide_negated", &self.wide_negated())
                .finish()
        } else {
            f.debug_tuple("LargeOffsets").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for LargeOffsets {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f, "LargeOffsets {{ Half={:?} Wide={:?} WideNegated={:?} }}", self.half(),
            self.wide(), self.wide_negated(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for LargeOffsets {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        LargeOffsets::new(
                u.float_in_range(16777216_f64..=16777343.5_f64)?,
                u.int_in_range(18446744073709551616..=18446744073709551871)?,
                u.int_in_range(2147483649..=18446744075857035264)?,
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// UnspecifiedLimits
///
/// - Standard ID: 1360 (0x550)
/// - Size: 8 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct UnspecifiedLimits {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 8],
}
impl UnspecifiedLimits {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x550).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const SELECTOR_MIN: u8 = 0_u8;
    pub const SELECTOR_MAX: u8 = 15_u8;
    pub const TWELVE_MIN: i16 = -2048_i16;
    pub const TWELVE_MAX: i16 = 2047_i16;
    pub const SCALED_MIN: i16 = -10_i16;
    pub const SCALED_MAX: i16 = 500_i16;
    pub const HALF_MIN: f32 = -64_f32;
    pub const HALF_MAX: f32 = 63.5_f32;
    pub const PAYLOAD_MIN: u8 = 0_u8;
    pub const PAYLOAD_MAX: u8 = 255_u8;
    /// Constructs a new `UnspecifiedLimits` message from values.
    pub fn new(
        selector: u8,
        twelve: i16,
        scaled: i16,
        half: f32,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_selector(selector)?;
        res.set_twelve(twelve)?;
        res.set_scaled(scaled)?;
        res.set_half(half)?;
        Ok(res)
    }
    /// Returns the raw `UnspecifiedLimits` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the raw value of `Selector`.
    ///
    /// - Start bit: 0
    /// - Signal size: 4 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn selector_raw_val(&self) -> u8 {
        self.raw[0] & 0x0f
    }
    /// Sets the raw value of `Selector`.
    #[allow(dead_code)]
    #[inline(always)]
    fn set_selector_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0xf0) | (value & 0x0f);
    }
    /// Selects the active multiplexed sub-message for `Selector`.
    pub fn selector_multiplexed(
        &self,
    ) -> Result<UnspecifiedLimitsSelectorIndex, CanError> {
        match self.selector_raw_val() {
            1 => {
                Ok(
                    UnspecifiedLimitsSelectorIndex::M1(UnspecifiedLimitsSelectorM1 {
                        raw: self.raw,
                    }),
                )
            }
            index => {
                Err(CanError::InvalidMultiplexor {
                    message_id: UnspecifiedLimits::MESSAGE_ID,
                    multiplexor: index.into(),
                })
            }
        }
    }
    /// Sets the value of `Selector`.
    #[inline(always)]
    fn set_selector(&mut self, value: u8) -> Result<(), CanError> {
        if !(0..=15).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: UnspecifiedLimits::MESSAGE_ID,
                signal: Some("Selector"),
            });
        }
        self.raw[0] = (self.raw[0] & 0xf0) | (value & 0x0f);
        Ok(())
    }
    /// Sets the raw value of `Selector` to 1, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m1(
        &mut self,
        value: UnspecifiedLimitsSelectorM1,
    ) -> Result<(), CanError> {
        self.raw[4] = value.raw[4];
        self.set_selector_raw_val(1);
        Ok(())
    }
    /// Returns the value of `Twelve`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn twelve(&self) -> i16 {
        self.twelve_raw_val()
    }
    /// Returns the raw value of `Twelve`.
    ///
    /// - Start bit: 4
    /// - Signal size: 12 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn twelve_raw_val(&self) -> i16 {
        ((u16::from(self.raw[0] >> 4) | (u16::from(self.raw[1]) << 4)).cast_signed()
            << 4) >> 4
    }
    /// Sets the raw value of `Twelve`.
    #[inline(always)]
    pub fn set_twelve_raw_val(&mut self, value: i16) {
        let value = u16::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = (self.raw[0] & 0x0f) | ((value.to_le_bytes()[0] << 4) & 0xf0);
        self.raw[1] = (value >> 4).to_le_bytes()[0];
    }
    /// Sets the value of `Twelve`.
    #[inline(always)]
    pub fn set_twelve(&mut self, value: i16) -> Result<(), CanError> {
        if !(-2048..=2047).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: UnspecifiedLimits::MESSAGE_ID,
                signal: Some("Twelve"),
            });
        }
        let value = u16::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = (self.raw[0] & 0x0f) | ((value.to_le_bytes()[0] << 4) & 0xf0);
        self.raw[1] = (value >> 4).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `Scaled`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 2
    /// - Offset: -10
    #[inline(always)]
    pub fn scaled(&self) -> i16 {
        let signal = self.raw[2];
        let factor = 2;
        i16::from(signal).saturating_mul(factor).saturating_sub(10)
    }
    /// Returns the raw value of `Scaled`.
    ///
    /// - Start bit: 16
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn scaled_raw_val(&self) -> u8 {
        self.raw[2]
    }
    /// Sets the raw value of `Scaled`.
    #[inline(always)]
    pub fn set_scaled_raw_val(&mut self, value: u8) {
        self.raw[2] = value;
    }
    /// Sets the value of `Scaled`.
    #[inline(always)]
    pub fn set_scaled(&mut self, value: i16) -> Result<(), CanError> {
        let factor = 2;
        let value = value
            .checked_add(10)
            .map(|v| {
                let round = (v % factor).unsigned_abs() >= 1;
                v / factor + i16::from(round) * v.signum()
            })
            .filter(|v| (0..=255).contains(v))
            .ok_or(CanError::ParameterOutOfRange {
                message_id: UnspecifiedLimits::MESSAGE_ID,
                signal: Some("Scaled"),
            })?;
        let value = value as u8;
        self.raw[2] = value;
        Ok(())
    }
    /// Returns the value of `Half`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 0.5
    /// - Offset: 0
    #[inline(always)]
    pub fn half(&self) -> f32 {
        let signal = self.raw[3].cast_signed();
        let factor = 0.5_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `Half`.
    ///
    /// - Start bit: 24
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn half_raw_val(&self) -> i8 {
        self.raw[3].cast_signed()
    }
    /// Sets the raw value of `Half`.
    #[inline(always)]
    pub fn set_half_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[3] = value;
    }
    /// Sets the value of `Half`.
    #[inline(always)]
    pub fn set_half(&mut self, value: f32) -> Result<(), CanError> {
        let factor = 0.5_f32;
        let offset = 0_f32;
        let value = (value - offset) / factor;
        if !(value > -128.5_f32 && value < 127.5_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: UnspecifiedLimits::MESSAGE_ID,
                signal: Some("Half"),
            });
        }
        let value = (value + 0.49999997_f32.copysign(value)) as i8;
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[3] = value;
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for UnspecifiedLimits {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for UnspecifiedLimits {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for UnspecifiedLimits {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("UnspecifiedLimits")
                .field("twelve", &self.twelve())
                .field("scaled", &self.scaled())
                .field("half", &self.half())
                .finish()
        } else {
            f.debug_tuple("UnspecifiedLimits").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for UnspecifiedLimits {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f, "UnspecifiedLimits {{ Twelve={:?} Scaled={:?} Half={:?} }}", self
            .twelve(), self.scaled(), self.half(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for UnspecifiedLimits {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        UnspecifiedLimits::new(
                u.int_in_range(0..=15)?,
                u.int_in_range(-2048..=2047)?,
                u.int_in_range(-10..=500)?,
                u.float_in_range(-64_f32..=63.5_f32)?,
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for multiplexed signal UnspecifiedLimits
#[derive(Clone, Copy)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum UnspecifiedLimitsSelectorIndex {
    M1(UnspecifiedLimitsSelectorM1),
}
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Copy)]
pub struct UnspecifiedLimitsSelectorM1 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 8],
}
impl Default for UnspecifiedLimitsSelectorM1 {
    fn default() -> Self {
        Self::new()
    }
}
impl UnspecifiedLimitsSelectorM1 {
    pub fn new() -> Self {
        Self { raw: [0x00; 8] }
    }
    /// Returns the value of `Payload`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn payload(&self) -> u8 {
        self.payload_raw_val()
    }
    /// Returns the raw value of `Payload`.
    ///
    /// - Start bit: 32
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn payload_raw_val(&self) -> u8 {
        self.raw[4]
    }
    /// Sets the raw value of `Payload`.
    #[inline(always)]
    pub fn set_payload_raw_val(&mut self, value: u8) {
        self.raw[4] = value;
    }
    /// Sets the value of `Payload`.
    #[inline(always)]
    pub fn set_payload(&mut self, value: u8) -> Result<(), CanError> {
        self.raw[4] = value;
        Ok(())
    }
}
/// InexactFactors
///
/// - Standard ID: 1361 (0x551)
/// - Size: 8 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct InexactFactors {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 8],
}
impl InexactFactors {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x551).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const MILLI_MIN: f32 = 0_f32;
    pub const MILLI_MAX: f32 = 65.535_f32;
    pub const TENTH_MIN: f32 = -52432.5_f32;
    pub const TENTH_MAX: f32 = 52425_f32;
    pub const DEGREES_MIN: f64 = -13.4217728_f64;
    pub const DEGREES_MAX: f64 = 13.4217727_f64;
    /// Constructs a new `InexactFactors` message from values.
    pub fn new(milli: f32, tenth: f32, degrees: f64) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_milli(milli)?;
        res.set_tenth(tenth)?;
        res.set_degrees(degrees)?;
        Ok(res)
    }
    /// Returns the raw `InexactFactors` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `Milli`.
    ///
    /// - Min: 0
    /// - Max: 65.535
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 0.001
    /// - Offset: 0
    #[inline(always)]
    pub fn milli(&self) -> f32 {
        let signal = u16::from(self.raw[0]) | (u16::from(self.raw[1]) << 8);
        let factor = 0.001_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `Milli`.
    ///
    /// - Start bit: 0
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn milli_raw_val(&self) -> u16 {
        u16::from(self.raw[0]) | (u16::from(self.raw[1]) << 8)
    }
    /// Sets the raw value of `Milli`.
    #[inline(always)]
    pub fn set_milli_raw_val(&mut self, value: u16) {
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `Milli`.
    #[inline(always)]
    pub fn set_milli(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_f32..=65.535_f32).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: InexactFactors::MESSAGE_ID,
                signal: Some("Milli"),
            });
        }
        let factor = 0.001_f32;
        let offset = 0_f32;
        let value = (value - offset) / factor;
        if !(value > -0.5_f32 && value < 65535.5_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: InexactFactors::MESSAGE_ID,
                signal: Some("Milli"),
            });
        }
        let value = (value + 0.49999997_f32) as u16;
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `Tenth`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 0.1
    /// - Offset: -3.7
    #[inline(always)]
    pub fn tenth(&self) -> f32 {
        let signal = ((u32::from(self.raw[2]) | (u32::from(self.raw[3]) << 8)
            | (u32::from(self.raw[4] & 0x0f) << 16))
            .cast_signed() << 12) >> 12;
        let factor = 0.1_f32;
        let offset = -3.7_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `Tenth`.
    ///
    /// - Start bit: 16
    /// - Signal size: 20 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn tenth_raw_val(&self) -> i32 {
        ((u32::from(self.raw[2]) | (u32::from(self.raw[3]) << 8)
            | (u32::from(self.raw[4] & 0x0f) << 16))
            .cast_signed() << 12) >> 12
    }
    /// Sets the raw value of `Tenth`.
    #[inline(always)]
    pub fn set_tenth_raw_val(&mut self, value: i32) {
        let value = u32::from_ne_bytes(value.to_ne_bytes());
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        self.raw[4] = (self.raw[4] & 0xf0) | ((value >> 16).to_le_bytes()[0] & 0x0f);
    }
    /// Sets the value of `Tenth`.
    #[inline(always)]
    pub fn set_tenth(&mut self, value: f32) -> Result<(), CanError> {
        let factor = 0.1_f32;
        let offset = -3.7_f32;
        let value = (value - offset) / factor;
        if !(value > -524288.5_f32 && value < 524287.5_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: InexactFactors::MESSAGE_ID,
                signal: Some("Tenth"),
            });
        }
        let value = (value + 0.49999997_f32.copysign(value)) as i32;
        let value = value.clamp(-524288, 524287);
        let value = u32::from_ne_bytes(value.to_ne_bytes());
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        self.raw[4] = (self.raw[4] & 0xf0) | ((value >> 16).to_le_bytes()[0] & 0x0f);
        Ok(())
    }
    /// Returns the value of `Degrees`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 0.0000001
    /// - Offset: 0
    #[inline(always)]
    pub fn degrees(&self) -> f64 {
        let signal = ((u32::from(self.raw[4] >> 4) | (u32::from(self.raw[5]) << 4)
            | (u32::from(self.raw[6]) << 12) | (u32::from(self.raw[7]) << 20))
            .cast_signed() << 4) >> 4;
        let factor = 0.0000001_f64;
        let offset = 0_f64;
        (signal as f64) * factor + offset
    }
    /// Returns the raw value of `Degrees`.
    ///
    /// - Start bit: 36
    /// - Signal size: 28 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn degrees_raw_val(&self) -> i32 {
        ((u32::from(self.raw[4] >> 4) | (u32::from(self.raw[5]) << 4)
            | (u32::from(self.raw[6]) << 12) | (u32::from(self.raw[7]) << 20))
            .cast_signed() << 4) >> 4
    }
    /// Sets the raw value of `Degrees`.
    #[inline(always)]
    pub fn set_degrees_raw_val(&mut self, value: i32) {
        let value = u32::from_ne_bytes(value.to_ne_bytes());
        self.raw[4] = (self.raw[4] & 0x0f) | ((value.to_le_bytes()[0] << 4) & 0xf0);
        self.raw[5] = (value >> 4).to_le_bytes()[0];
        self.raw[6] = (value >> 12).to_le_bytes()[0];
        self.raw[7] = (value >> 20).to_le_bytes()[0];
    }
    /// Sets the value of `Degrees`.
    #[inline(always)]
    pub fn set_degrees(&mut self, value: f64) -> Result<(), CanError> {
        let factor = 0.0000001_f64;
        let offset = 0_f64;
        let value = (value - offset) / factor;
        if !(value > -134217728.5_f64 && value < 134217727.5_f64) {
            return Err(CanError::ParameterOutOfRange {
                message_id: InexactFactors::MESSAGE_ID,
                signal: Some("Degrees"),
            });
        }
        let value = (value + 0.49999999999999994_f64.copysign(value)) as i32;
        let value = value.clamp(-134217728, 134217727);
        let value = u32::from_ne_bytes(value.to_ne_bytes());
        self.raw[4] = (self.raw[4] & 0x0f) | ((value.to_le_bytes()[0] << 4) & 0xf0);
        self.raw[5] = (value >> 4).to_le_bytes()[0];
        self.raw[6] = (value >> 12).to_le_bytes()[0];
        self.raw[7] = (value >> 20).to_le_bytes()[0];
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for InexactFactors {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for InexactFactors {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for InexactFactors {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("InexactFactors")
                .field("milli", &self.milli())
                .field("tenth", &self.tenth())
                .field("degrees", &self.degrees())
                .finish()
        } else {
            f.debug_tuple("InexactFactors").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for InexactFactors {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f, "InexactFactors {{ Milli={:?} Tenth={:?} Degrees={:?} }}", self.milli(),
            self.tenth(), self.degrees(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for InexactFactors {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        InexactFactors::new(
                u.float_in_range(0_f32..=65.535_f32)?,
                u.float_in_range(-52432.5_f32..=52425_f32)?,
                u.float_in_range(-13.4217728_f64..=13.4217727_f64)?,
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// InexactLimits
///
/// - Standard ID: 1390 (0x56e)
/// - Size: 8 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct InexactLimits {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 8],
}
impl InexactLimits {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x56e).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const TENTH_MIN: f32 = -40_f32;
    pub const TENTH_MAX: f32 = 62.3_f32;
    pub const NEGATED_MIN: f32 = -142.3_f32;
    pub const NEGATED_MAX: f32 = -40_f32;
    pub const ROUNDED_MIN: f32 = 0_f32;
    pub const ROUNDED_MAX: f32 = 511.992_f32;
    pub const LIMITED_MIN: f32 = 0.25_f32;
    pub const LIMITED_MAX: f32 = 10_f32;
    /// Constructs a new `InexactLimits` message from values.
    pub fn new(
        tenth: f32,
        negated: f32,
        rounded: f32,
        limited: f32,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_tenth(tenth)?;
        res.set_negated(negated)?;
        res.set_rounded(rounded)?;
        res.set_limited(limited)?;
        Ok(res)
    }
    /// Returns the raw `InexactLimits` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `Tenth`.
    ///
    /// - Min: -40
    /// - Max: 62.3
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 0.1
    /// - Offset: -40
    #[inline(always)]
    pub fn tenth(&self) -> f32 {
        let signal = u16::from(self.raw[0]) | (u16::from(self.raw[1] & 0x03) << 8);
        let factor = 0.1_f32;
        let offset = -40_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `Tenth`.
    ///
    /// - Start bit: 0
    /// - Signal size: 10 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn tenth_raw_val(&self) -> u16 {
        u16::from(self.raw[0]) | (u16::from(self.raw[1] & 0x03) << 8)
    }
    /// Sets the raw value of `Tenth`.
    #[inline(always)]
    pub fn set_tenth_raw_val(&mut self, value: u16) {
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (self.raw[1] & 0xfc) | ((value >> 8).to_le_bytes()[0] & 0x03);
    }
    /// Sets the value of `Tenth`.
    #[inline(always)]
    pub fn set_tenth(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(-40_f32..=62.300003_f32).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: InexactLimits::MESSAGE_ID,
                signal: Some("Tenth"),
            });
        }
        let factor = 0.1_f32;
        let offset = -40_f32;
        let value = (value - offset) / factor;
        if !(value > -0.5_f32 && value < 1023.5_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: InexactLimits::MESSAGE_ID,
                signal: Some("Tenth"),
            });
        }
        let value = (value + 0.49999997_f32) as u16;
        let value = value.clamp(0, 1023);
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (self.raw[1] & 0xfc) | ((value >> 8).to_le_bytes()[0] & 0x03);
        Ok(())
    }
    /// Returns the value of `Negated`.
    ///
    /// - Min: -142.3
    /// - Max: -40
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: -0.1
    /// - Offset: -40
    #[inline(always)]
    pub fn negated(&self) -> f32 {
        let signal = u16::from(self.raw[1] >> 2) | (u16::from(self.raw[2] & 0x0f) << 6);
        let factor = -0.1_f32;
        let offset = -40_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `Negated`.
    ///
    /// - Start bit: 10
    /// - Signal size: 10 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn negated_raw_val(&self) -> u16 {
        u16::from(self.raw[1] >> 2) | (u16::from(self.raw[2] & 0x0f) << 6)
    }
    /// Sets the raw value of `Negated`.
    #[inline(always)]
    pub fn set_negated_raw_val(&mut self, value: u16) {
        self.raw[1] = (self.raw[1] & 0x03) | ((value.to_le_bytes()[0] << 2) & 0xfc);
        self.raw[2] = (self.raw[2] & 0xf0) | ((value >> 6).to_le_bytes()[0] & 0x0f);
    }
    /// Sets the value of `Negated`.
    #[inline(always)]
    pub fn set_negated(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(-142.3_f32..=-40_f32).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: InexactLimits::MESSAGE_ID,
                signal: Some("Negated"),
            });
        }
        let factor = -0.1_f32;
        let offset = -40_f32;
        let value = (value - offset) / factor;
        if !(value > -0.5_f32 && value < 1023.5_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: InexactLimits::MESSAGE_ID,
                signal: Some("Negated"),
            });
        }
        let value = (value + 0.49999997_f32) as u16;
        let value = value.clamp(0, 1023);
        self.raw[1] = (self.raw[1] & 0x03) | ((value.to_le_bytes()[0] << 2) & 0xfc);
        self.raw[2] = (self.raw[2] & 0xf0) | ((value >> 6).to_le_bytes()[0] & 0x0f);
        Ok(())
    }
    /// Returns the value of `Rounded`.
    ///
    /// - Min: 0
    /// - Max: 511.992
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 0.0078125
    /// - Offset: 0
    #[inline(always)]
    pub fn rounded(&self) -> f32 {
        let signal = u16::from(self.raw[2] >> 4) | (u16::from(self.raw[3]) << 4)
            | (u16::from(self.raw[4] & 0x0f) << 12);
        let factor = 0.0078125_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `Rounded`.
    ///
    /// - Start bit: 20
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn rounded_raw_val(&self) -> u16 {
        u16::from(self.raw[2] >> 4) | (u16::from(self.raw[3]) << 4)
            | (u16::from(self.raw[4] & 0x0f) << 12)
    }
    /// Sets the raw value of `Rounded`.
    #[inline(always)]
    pub fn set_rounded_raw_val(&mut self, value: u16) {
        self.raw[2] = (self.raw[2] & 0x0f) | ((value.to_le_bytes()[0] << 4) & 0xf0);
        self.raw[3] = (value >> 4).to_le_bytes()[0];
        self.raw[4] = (self.raw[4] & 0xf0) | ((value >> 12).to_le_bytes()[0] & 0x0f);
    }
    /// Sets the value of `Rounded`.
    #[inline(always)]
    pub fn set_rounded(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_f32..=511.9922_f32).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: InexactLimits::MESSAGE_ID,
                signal: Some("Rounded"),
            });
        }
        let factor = 0.0078125_f32;
        let offset = 0_f32;
        let value = (value - offset) / factor;
        if !(value > -0.5_f32 && value < 65535.5_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: InexactLimits::MESSAGE_ID,
                signal: Some("Rounded"),
            });
        }
        let value = (value + 0.49999997_f32) as u16;
        self.raw[2] = (self.raw[2] & 0x0f) | ((value.to_le_bytes()[0] << 4) & 0xf0);
        self.raw[3] = (value >> 4).to_le_bytes()[0];
        self.raw[4] = (self.raw[4] & 0xf0) | ((value >> 12).to_le_bytes()[0] & 0x0f);
        Ok(())
    }
    /// Returns the value of `Limited`.
    ///
    /// - Min: 0.25
    /// - Max: 10
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 0.1
    /// - Offset: 0
    #[inline(always)]
    pub fn limited(&self) -> f32 {
        let signal = (self.raw[4] >> 4) | ((self.raw[5] & 0x0f) << 4);
        let factor = 0.1_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `Limited`.
    ///
    /// - Start bit: 36
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn limited_raw_val(&self) -> u8 {
        (self.raw[4] >> 4) | ((self.raw[5] & 0x0f) << 4)
    }
    /// Sets the raw value of `Limited`.
    #[inline(always)]
    pub fn set_limited_raw_val(&mut self, value: u8) {
        self.raw[4] = (self.raw[4] & 0x0f) | ((value << 4) & 0xf0);
        self.raw[5] = (self.raw[5] & 0xf0) | ((value >> 4) & 0x0f);
    }
    /// Sets the value of `Limited`.
    #[inline(always)]
    pub fn set_limited(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0.25_f32..=10_f32).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: InexactLimits::MESSAGE_ID,
                signal: Some("Limited"),
            });
        }
        let factor = 0.1_f32;
        let offset = 0_f32;
        let value = (value - offset) / factor;
        if !(value > -0.5_f32 && value < 255.5_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: InexactLimits::MESSAGE_ID,
                signal: Some("Limited"),
            });
        }
        let value = (value + 0.49999997_f32) as u8;
        self.raw[4] = (self.raw[4] & 0x0f) | ((value << 4) & 0xf0);
        self.raw[5] = (self.raw[5] & 0xf0) | ((value >> 4) & 0x0f);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for InexactLimits {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for InexactLimits {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for InexactLimits {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("InexactLimits")
                .field("tenth", &self.tenth())
                .field("negated", &self.negated())
                .field("rounded", &self.rounded())
                .field("limited", &self.limited())
                .finish()
        } else {
            f.debug_tuple("InexactLimits").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for InexactLimits {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f, "InexactLimits {{ Tenth={:?} Negated={:?} Rounded={:?} Limited={:?} }}",
            self.tenth(), self.negated(), self.rounded(), self.limited(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for InexactLimits {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        InexactLimits::new(
                u.float_in_range(-40_f32..=62.3_f32)?,
                u.float_in_range(-142.3_f32..=-40_f32)?,
                u.float_in_range(0_f32..=511.992_f32)?,
                u.float_in_range(0.25_f32..=10_f32)?,
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// ScaledIntegers
///
/// - Standard ID: 1391 (0x56f)
/// - Size: 4 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct ScaledIntegers {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 4],
}
impl ScaledIntegers {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x56f).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 4;
    pub const TENS_MIN: u16 = 0_u16;
    pub const TENS_MAX: u16 = 2550_u16;
    pub const NEGATED_MIN: i16 = -2545_i16;
    pub const NEGATED_MAX: i16 = 5_i16;
    pub const THIRDS_MIN: i16 = -384_i16;
    pub const THIRDS_MAX: i16 = 381_i16;
    pub const FULL_MIN: i16 = -32768_i16;
    pub const FULL_MAX: i16 = 32512_i16;
    /// Constructs a new `ScaledIntegers` message from values.
    pub fn new(
        tens: u16,
        negated: i16,
        thirds: i16,
        full: i16,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 4] };
        res.set_tens(tens)?;
        res.set_negated(negated)?;
        res.set_thirds(thirds)?;
        res.set_full(full)?;
        Ok(res)
    }
    /// Returns the raw `ScaledIntegers` message payload.
    pub fn raw(&self) -> &[u8; 4] {
        &self.raw
    }
    /// Returns the value of `Tens`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 10
    /// - Offset: 0
    #[inline(always)]
    pub fn tens(&self) -> u16 {
        let signal = self.raw[0];
        let factor = 10;
        u16::from(signal).saturating_mul(factor).saturating_add(0)
    }
    /// Returns the raw value of `Tens`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn tens_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `Tens`.
    #[inline(always)]
    pub fn set_tens_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Sets the value of `Tens`.
    #[inline(always)]
    pub fn set_tens(&mut self, value: u16) -> Result<(), CanError> {
        let factor = 10;
        let value = value
            .checked_sub(0)
            .map(|v| {
                let round = (v % factor) >= 5;
                v / factor + u16::from(round)
            })
            .filter(|v| (0..=255).contains(v))
            .ok_or(CanError::ParameterOutOfRange {
                message_id: ScaledIntegers::MESSAGE_ID,
                signal: Some("Tens"),
            })?;
        let value = value as u8;
        self.raw[0] = value;
        Ok(())
    }
    /// Returns the value of `Negated`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: -10
    /// - Offset: 5
    #[inline(always)]
    pub fn negated(&self) -> i16 {
        let signal = self.raw[1];
        let factor = -10;
        i16::from(signal).saturating_mul(factor).saturating_add(5)
    }
    /// Returns the raw value of `Negated`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn negated_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `Negated`.
    #[inline(always)]
    pub fn set_negated_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Sets the value of `Negated`.
    #[inline(always)]
    pub fn set_negated(&mut self, value: i16) -> Result<(), CanError> {
        let factor = -10;
        let value = value
            .checked_sub(5)
            .map(|v| {
                let round = (v % factor).unsigned_abs() >= 5;
                v / factor - i16::from(round) * v.signum()
            })
            .filter(|v| (0..=255).contains(v))
            .ok_or(CanError::ParameterOutOfRange {
                message_id: ScaledIntegers::MESSAGE_ID,
                signal: Some("Negated"),
            })?;
        let value = value as u8;
        self.raw[1] = value;
        Ok(())
    }
    /// Returns the value of `Thirds`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 3
    /// - Offset: 0
    #[inline(always)]
    pub fn thirds(&self) -> i16 {
        let signal = self.raw[2].cast_signed();
        let factor = 3;
        i16::from(signal).saturating_mul(factor).saturating_add(0)
    }
    /// Returns the raw value of `Thirds`.
    ///
    /// - Start bit: 16
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn thirds_raw_val(&self) -> i8 {
        self.raw[2].cast_signed()
    }
    /// Sets the raw value of `Thirds`.
    #[inline(always)]
    pub fn set_thirds_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[2] = value;
    }
    /// Sets the value of `Thirds`.
    #[inline(always)]
    pub fn set_thirds(&mut self, value: i16) -> Result<(), CanError> {
        let factor = 3;
        let value = value
            .checked_sub(0)
            .map(|v| {
                let round = (v % factor).unsigned_abs() >= 2;
                v / factor + i16::from(round) * v.signum()
            })
            .filter(|v| (-128..=127).contains(v))
            .ok_or(CanError::ParameterOutOfRange {
                message_id: ScaledIntegers::MESSAGE_ID,
                signal: Some("Thirds"),
            })?;
        let value = value as i8;
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[2] = value;
        Ok(())
    }
    /// Returns the value of `Full`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 256
    /// - Offset: 0
    #[inline(always)]
    pub fn full(&self) -> i16 {
        let signal = self.raw[3].cast_signed();
        let factor = 256;
        i16::from(signal).saturating_mul(factor).saturating_add(0)
    }
    /// Returns the raw value of `Full`.
    ///
    /// - Start bit: 24
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn full_raw_val(&self) -> i8 {
        self.raw[3].cast_signed()
    }
    /// Sets the raw value of `Full`.
    #[inline(always)]
    pub fn set_full_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[3] = value;
    }
    /// Sets the value of `Full`.
    #[inline(always)]
    pub fn set_full(&mut self, value: i16) -> Result<(), CanError> {
        let factor = 256;
        let value = value
            .checked_sub(0)
            .map(|v| {
                let round = (v % factor).unsigned_abs() >= 128;
                v / factor + i16::from(round) * v.signum()
            })
            .filter(|v| (-128..=127).contains(v))
            .ok_or(CanError::ParameterOutOfRange {
                message_id: ScaledIntegers::MESSAGE_ID,
                signal: Some("Full"),
            })?;
        let value = value as i8;
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[3] = value;
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for ScaledIntegers {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 4 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 4];
        raw.copy_from_slice(&payload[..4]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for ScaledIntegers {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for ScaledIntegers {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("ScaledIntegers")
                .field("tens", &self.tens())
                .field("negated", &self.negated())
                .field("thirds", &self.thirds())
                .field("full", &self.full())
                .finish()
        } else {
            f.debug_tuple("ScaledIntegers").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for ScaledIntegers {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f, "ScaledIntegers {{ Tens={:?} Negated={:?} Thirds={:?} Full={:?} }}", self
            .tens(), self.negated(), self.thirds(), self.full(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for ScaledIntegers {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        ScaledIntegers::new(
                u.int_in_range(0..=2550)?,
                u.int_in_range(-2545..=5)?,
                u.int_in_range(-384..=381)?,
                u.int_in_range(-32768..=32512)?,
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// WideFloats
///
/// - Standard ID: 1373 (0x55d)
/// - Size: 12 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct WideFloats {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 12],
}
impl WideFloats {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x55d).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 12;
    pub const SINGLE_MIN: f32 = -340000000000000000000000000000000000000_f32;
    pub const SINGLE_MAX: f32 = 340000000000000000000000000000000000000_f32;
    pub const DOUBLE_MIN: f64 = -170000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000_f64;
    pub const DOUBLE_MAX: f64 = 170000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000_f64;
    /// Constructs a new `WideFloats` message from values.
    pub fn new(single: f32, double: f64) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 12] };
        res.set_single(single)?;
        res.set_double(double)?;
        Ok(res)
    }
    /// Returns the raw `WideFloats` message payload.
    pub fn raw(&self) -> &[u8; 12] {
        &self.raw
    }
    /// Returns the value of `Single`.
    ///
    /// - Min: -340000000000000000000000000000000000000
    /// - Max: 340000000000000000000000000000000000000
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn single(&self) -> f32 {
        f32::from_bits(
            u32::from(self.raw[0]) | (u32::from(self.raw[1]) << 8)
                | (u32::from(self.raw[2]) << 16) | (u32::from(self.raw[3]) << 24),
        )
    }
    /// Returns the raw value of `Single`.
    ///
    /// - Start bit: 0
    /// - Signal size: 32 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn single_raw_val(&self) -> i32 {
        (u32::from(self.raw[0]) | (u32::from(self.raw[1]) << 8)
            | (u32::from(self.raw[2]) << 16) | (u32::from(self.raw[3]) << 24))
            .cast_signed()
    }
    /// Sets the raw value of `Single`.
    #[inline(always)]
    pub fn set_single_raw_val(&mut self, value: i32) {
        let value = u32::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
        self.raw[2] = (value >> 16).to_le_bytes()[0];
        self.raw[3] = (value >> 24).to_le_bytes()[0];
    }
    /// Sets the value of `Single`.
    #[inline(always)]
    pub fn set_single(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(-340000000000000000000000000000000000000_f32..=340000000000000000000000000000000000000_f32)
            .contains(&value)
        {
            return Err(CanError::ParameterOutOfRange {
                message_id: WideFloats::MESSAGE_ID,
                signal: Some("Single"),
            });
        }
        let value = value.to_bits();
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
        self.raw[2] = (value >> 16).to_le_bytes()[0];
        self.raw[3] = (value >> 24).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `Double`.
    ///
    /// - Min: -170000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000
    /// - Max: 170000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn double(&self) -> f64 {
        f64::from_bits(
            u64::from(self.raw[4]) | (u64::from(self.raw[5]) << 8)
                | (u64::from(self.raw[6]) << 16) | (u64::from(self.raw[7]) << 24)
                | (u64::from(self.raw[8]) << 32) | (u64::from(self.raw[9]) << 40)
                | (u64::from(self.raw[10]) << 48) | (u64::from(self.raw[11]) << 56),
        )
    }
    /// Returns the raw value of `Double`.
    ///
    /// - Start bit: 32
    /// - Signal size: 64 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn double_raw_val(&self) -> i64 {
        (u64::from(self.raw[4]) | (u64::from(self.raw[5]) << 8)
            | (u64::from(self.raw[6]) << 16) | (u64::from(self.raw[7]) << 24)
            | (u64::from(self.raw[8]) << 32) | (u64::from(self.raw[9]) << 40)
            | (u64::from(self.raw[10]) << 48) | (u64::from(self.raw[11]) << 56))
            .cast_signed()
    }
    /// Sets the raw value of `Double`.
    #[inline(always)]
    pub fn set_double_raw_val(&mut self, value: i64) {
        let value = u64::from_ne_bytes(value.to_ne_bytes());
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        self.raw[6] = (value >> 16).to_le_bytes()[0];
        self.raw[7] = (value >> 24).to_le_bytes()[0];
        self.raw[8] = (value >> 32).to_le_bytes()[0];
        self.raw[9] = (value >> 40).to_le_bytes()[0];
        self.raw[10] = (value >> 48).to_le_bytes()[0];
        self.raw[11] = (value >> 56).to_le_bytes()[0];
    }
    /// Sets the value of `Double`.
    #[inline(always)]
    pub fn set_double(&mut self, value: f64) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(-170000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000_f64..=170000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000_f64)
            .contains(&value)
        {
            return Err(CanError::ParameterOutOfRange {
                message_id: WideFloats::MESSAGE_ID,
                signal: Some("Double"),
            });
        }
        let value = value.to_bits();
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        self.raw[6] = (value >> 16).to_le_bytes()[0];
        self.raw[7] = (value >> 24).to_le_bytes()[0];
        self.raw[8] = (value >> 32).to_le_bytes()[0];
        self.raw[9] = (value >> 40).to_le_bytes()[0];
        self.raw[10] = (value >> 48).to_le_bytes()[0];
        self.raw[11] = (value >> 56).to_le_bytes()[0];
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for WideFloats {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 12 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 12];
        raw.copy_from_slice(&payload[..12]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for WideFloats {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for WideFloats {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("WideFloats")
                .field("single", &self.single())
                .field("double", &self.double())
                .finish()
        } else {
            f.debug_tuple("WideFloats").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for WideFloats {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f, "WideFloats {{ Single={:?} Double={:?} }}", self.single(), self.double(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for WideFloats {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        WideFloats::new(
                u
                    .float_in_range(
                        -340000000000000000000000000000000000000_f32..=340000000000000000000000000000000000000_f32,
                    )?,
                u
                    .float_in_range(
                        -170000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000_f64..=170000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000_f64,
                    )?,
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// IeeeFloats
///
/// - Standard ID: 1362 (0x552)
/// - Size: 24 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct IeeeFloats {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 24],
}
impl IeeeFloats {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x552).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 24;
    pub const SINGLE_MIN: f32 = f32::MIN;
    pub const SINGLE_MAX: f32 = f32::MAX;
    pub const DOUBLE_MIN: f64 = f64::MIN;
    pub const DOUBLE_MAX: f64 = f64::MAX;
    pub const SCALED_MIN: f32 = -100_f32;
    pub const SCALED_MAX: f32 = 100_f32;
    /// Constructs a new `IeeeFloats` message from values.
    pub fn new(single: f32, double: f64, scaled: f32) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 24] };
        res.set_single(single)?;
        res.set_double(double)?;
        res.set_scaled(scaled)?;
        Ok(res)
    }
    /// Returns the raw `IeeeFloats` message payload.
    pub fn raw(&self) -> &[u8; 24] {
        &self.raw
    }
    /// Returns the value of `Single`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn single(&self) -> f32 {
        f32::from_bits(
            u32::from(self.raw[0] >> 4) | (u32::from(self.raw[1]) << 4)
                | (u32::from(self.raw[2]) << 12) | (u32::from(self.raw[3]) << 20)
                | (u32::from(self.raw[4] & 0x0f) << 28),
        )
    }
    /// Returns the raw value of `Single`.
    ///
    /// - Start bit: 4
    /// - Signal size: 32 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn single_raw_val(&self) -> i32 {
        (u32::from(self.raw[0] >> 4) | (u32::from(self.raw[1]) << 4)
            | (u32::from(self.raw[2]) << 12) | (u32::from(self.raw[3]) << 20)
            | (u32::from(self.raw[4] & 0x0f) << 28))
            .cast_signed()
    }
    /// Sets the raw value of `Single`.
    #[inline(always)]
    pub fn set_single_raw_val(&mut self, value: i32) {
        let value = u32::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = (self.raw[0] & 0x0f) | ((value.to_le_bytes()[0] << 4) & 0xf0);
        self.raw[1] = (value >> 4).to_le_bytes()[0];
        self.raw[2] = (value >> 12).to_le_bytes()[0];
        self.raw[3] = (value >> 20).to_le_bytes()[0];
        self.raw[4] = (self.raw[4] & 0xf0) | ((value >> 28).to_le_bytes()[0] & 0x0f);
    }
    /// Sets the value of `Single`.
    #[inline(always)]
    pub fn set_single(&mut self, value: f32) -> Result<(), CanError> {
        let value = value.to_bits();
        self.raw[0] = (self.raw[0] & 0x0f) | ((value.to_le_bytes()[0] << 4) & 0xf0);
        self.raw[1] = (value >> 4).to_le_bytes()[0];
        self.raw[2] = (value >> 12).to_le_bytes()[0];
        self.raw[3] = (value >> 20).to_le_bytes()[0];
        self.raw[4] = (self.raw[4] & 0xf0) | ((value >> 28).to_le_bytes()[0] & 0x0f);
        Ok(())
    }
    /// Returns the value of `Double`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn double(&self) -> f64 {
        f64::from_bits(
            (u64::from(self.raw[8]) << 56) | (u64::from(self.raw[9]) << 48)
                | (u64::from(self.raw[10]) << 40) | (u64::from(self.raw[11]) << 32)
                | (u64::from(self.raw[12]) << 24) | (u64::from(self.raw[13]) << 16)
                | (u64::from(self.raw[14]) << 8) | u64::from(self.raw[15]),
        )
    }
    /// Returns the raw value of `Double`.
    ///
    /// - Start bit: 71
    /// - Signal size: 64 bits
    /// - Byte order: BigEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn double_raw_val(&self) -> i64 {
        ((u64::from(self.raw[8]) << 56) | (u64::from(self.raw[9]) << 48)
            | (u64::from(self.raw[10]) << 40) | (u64::from(self.raw[11]) << 32)
            | (u64::from(self.raw[12]) << 24) | (u64::from(self.raw[13]) << 16)
            | (u64::from(self.raw[14]) << 8) | u64::from(self.raw[15]))
            .cast_signed()
    }
    /// Sets the raw value of `Double`.
    #[inline(always)]
    pub fn set_double_raw_val(&mut self, value: i64) {
        let value = u64::from_ne_bytes(value.to_ne_bytes());
        self.raw[8] = (value >> 56).to_le_bytes()[0];
        self.raw[9] = (value >> 48).to_le_bytes()[0];
        self.raw[10] = (value >> 40).to_le_bytes()[0];
        self.raw[11] = (value >> 32).to_le_bytes()[0];
        self.raw[12] = (value >> 24).to_le_bytes()[0];
        self.raw[13] = (value >> 16).to_le_bytes()[0];
        self.raw[14] = (value >> 8).to_le_bytes()[0];
        self.raw[15] = value.to_le_bytes()[0];
    }
    /// Sets the value of `Double`.
    #[inline(always)]
    pub fn set_double(&mut self, value: f64) -> Result<(), CanError> {
        let value = value.to_bits();
        self.raw[8] = (value >> 56).to_le_bytes()[0];
        self.raw[9] = (value >> 48).to_le_bytes()[0];
        self.raw[10] = (value >> 40).to_le_bytes()[0];
        self.raw[11] = (value >> 32).to_le_bytes()[0];
        self.raw[12] = (value >> 24).to_le_bytes()[0];
        self.raw[13] = (value >> 16).to_le_bytes()[0];
        self.raw[14] = (value >> 8).to_le_bytes()[0];
        self.raw[15] = value.to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `Scaled`.
    ///
    /// - Min: -100
    /// - Max: 100
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 0.5
    /// - Offset: 10
    #[inline(always)]
    pub fn scaled(&self) -> f32 {
        let factor = 0.5_f32;
        let offset = 10_f32;
        f32::from_bits(
            u32::from(self.raw[16]) | (u32::from(self.raw[17]) << 8)
                | (u32::from(self.raw[18]) << 16) | (u32::from(self.raw[19]) << 24),
        ) * factor + offset
    }
    /// Returns the raw value of `Scaled`.
    ///
    /// - Start bit: 128
    /// - Signal size: 32 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn scaled_raw_val(&self) -> u32 {
        u32::from(self.raw[16]) | (u32::from(self.raw[17]) << 8)
            | (u32::from(self.raw[18]) << 16) | (u32::from(self.raw[19]) << 24)
    }
    /// Sets the raw value of `Scaled`.
    #[inline(always)]
    pub fn set_scaled_raw_val(&mut self, value: u32) {
        self.raw[16] = value.to_le_bytes()[0];
        self.raw[17] = (value >> 8).to_le_bytes()[0];
        self.raw[18] = (value >> 16).to_le_bytes()[0];
        self.raw[19] = (value >> 24).to_le_bytes()[0];
    }
    /// Sets the value of `Scaled`.
    #[inline(always)]
    pub fn set_scaled(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(-100_f32..=100_f32).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: IeeeFloats::MESSAGE_ID,
                signal: Some("Scaled"),
            });
        }
        let factor = 0.5_f32;
        let offset = 10_f32;
        let raw = (value - offset) / factor;
        if value.is_finite() && !raw.is_finite() {
            return Err(CanError::ParameterOutOfRange {
                message_id: IeeeFloats::MESSAGE_ID,
                signal: Some("Scaled"),
            });
        }
        let value = raw;
        let value = value.to_bits();
        self.raw[16] = value.to_le_bytes()[0];
        self.raw[17] = (value >> 8).to_le_bytes()[0];
        self.raw[18] = (value >> 16).to_le_bytes()[0];
        self.raw[19] = (value >> 24).to_le_bytes()[0];
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for IeeeFloats {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 24 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 24];
        raw.copy_from_slice(&payload[..24]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for IeeeFloats {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for IeeeFloats {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("IeeeFloats")
                .field("single", &self.single())
                .field("double", &self.double())
                .field("scaled", &self.scaled())
                .finish()
        } else {
            f.debug_tuple("IeeeFloats").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for IeeeFloats {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f, "IeeeFloats {{ Single={:?} Double={:?} Scaled={:?} }}", self.single(),
            self.double(), self.scaled(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for IeeeFloats {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        IeeeFloats::new(
                u.arbitrary::<f32>()?,
                u.arbitrary::<f64>()?,
                u.float_in_range(-100_f32..=100_f32)?,
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// ScaledFloats
///
/// - Standard ID: 1359 (0x54f)
/// - Size: 4 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct ScaledFloats {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 4],
}
impl ScaledFloats {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x54f).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 4;
    pub const HALF_MIN: f32 = f32::MIN;
    pub const HALF_MAX: f32 = f32::MAX;
    /// Constructs a new `ScaledFloats` message from values.
    pub fn new(half: f32) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 4] };
        res.set_half(half)?;
        Ok(res)
    }
    /// Returns the raw `ScaledFloats` message payload.
    pub fn raw(&self) -> &[u8; 4] {
        &self.raw
    }
    /// Returns the value of `Half`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 0.5
    /// - Offset: 0
    #[inline(always)]
    pub fn half(&self) -> f32 {
        let factor = 0.5_f32;
        let offset = 0_f32;
        f32::from_bits(
            u32::from(self.raw[0]) | (u32::from(self.raw[1]) << 8)
                | (u32::from(self.raw[2]) << 16) | (u32::from(self.raw[3]) << 24),
        ) * factor + offset
    }
    /// Returns the raw value of `Half`.
    ///
    /// - Start bit: 0
    /// - Signal size: 32 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn half_raw_val(&self) -> i32 {
        (u32::from(self.raw[0]) | (u32::from(self.raw[1]) << 8)
            | (u32::from(self.raw[2]) << 16) | (u32::from(self.raw[3]) << 24))
            .cast_signed()
    }
    /// Sets the raw value of `Half`.
    #[inline(always)]
    pub fn set_half_raw_val(&mut self, value: i32) {
        let value = u32::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
        self.raw[2] = (value >> 16).to_le_bytes()[0];
        self.raw[3] = (value >> 24).to_le_bytes()[0];
    }
    /// Sets the value of `Half`.
    #[inline(always)]
    pub fn set_half(&mut self, value: f32) -> Result<(), CanError> {
        let factor = 0.5_f32;
        let offset = 0_f32;
        let raw = (value - offset) / factor;
        if value.is_finite() && !raw.is_finite() {
            return Err(CanError::ParameterOutOfRange {
                message_id: ScaledFloats::MESSAGE_ID,
                signal: Some("Half"),
            });
        }
        let value = raw;
        let value = value.to_bits();
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
        self.raw[2] = (value >> 16).to_le_bytes()[0];
        self.raw[3] = (value >> 24).to_le_bytes()[0];
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for ScaledFloats {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 4 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 4];
        raw.copy_from_slice(&payload[..4]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for ScaledFloats {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for ScaledFloats {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("ScaledFloats").field("half", &self.half()).finish()
        } else {
            f.debug_tuple("ScaledFloats").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for ScaledFloats {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "ScaledFloats {{ Half={:?} }}", self.half(),);
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for ScaledFloats {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        ScaledFloats::new(u.arbitrary::<f32>()?)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Halves
///
/// - Standard ID: 1358 (0x54e)
/// - Size: 8 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct Halves {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 8],
}
impl Halves {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x54e).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const NARROW_MIN: f32 = 0_f32;
    pub const NARROW_MAX: f32 = 127.5_f32;
    pub const WIDE_MIN: f64 = 0_f64;
    pub const WIDE_MAX: f64 = 4503599627370495.5_f64;
    /// Constructs a new `Halves` message from values.
    pub fn new(narrow: f32, wide: f64) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_narrow(narrow)?;
        res.set_wide(wide)?;
        Ok(res)
    }
    /// Returns the raw `Halves` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `Narrow`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 0.5
    /// - Offset: 0
    #[inline(always)]
    pub fn narrow(&self) -> f32 {
        let signal = self.raw[0];
        let factor = 0.5_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `Narrow`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn narrow_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `Narrow`.
    #[inline(always)]
    pub fn set_narrow_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Sets the value of `Narrow`.
    #[inline(always)]
    pub fn set_narrow(&mut self, value: f32) -> Result<(), CanError> {
        let factor = 0.5_f32;
        let offset = 0_f32;
        let value = (value - offset) / factor;
        if !(value > -0.5_f32 && value < 255.5_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Halves::MESSAGE_ID,
                signal: Some("Narrow"),
            });
        }
        let value = (value + 0.49999997_f32) as u8;
        self.raw[0] = value;
        Ok(())
    }
    /// Returns the value of `Wide`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 0.5
    /// - Offset: 0
    #[inline(always)]
    pub fn wide(&self) -> f64 {
        let signal = u64::from(self.raw[1]) | (u64::from(self.raw[2]) << 8)
            | (u64::from(self.raw[3]) << 16) | (u64::from(self.raw[4]) << 24)
            | (u64::from(self.raw[5]) << 32) | (u64::from(self.raw[6]) << 40)
            | (u64::from(self.raw[7] & 0x1f) << 48);
        let factor = 0.5_f64;
        let offset = 0_f64;
        (signal as f64) * factor + offset
    }
    /// Returns the raw value of `Wide`.
    ///
    /// - Start bit: 8
    /// - Signal size: 53 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn wide_raw_val(&self) -> u64 {
        u64::from(self.raw[1]) | (u64::from(self.raw[2]) << 8)
            | (u64::from(self.raw[3]) << 16) | (u64::from(self.raw[4]) << 24)
            | (u64::from(self.raw[5]) << 32) | (u64::from(self.raw[6]) << 40)
            | (u64::from(self.raw[7] & 0x1f) << 48)
    }
    /// Sets the raw value of `Wide`.
    #[inline(always)]
    pub fn set_wide_raw_val(&mut self, value: u64) {
        self.raw[1] = value.to_le_bytes()[0];
        self.raw[2] = (value >> 8).to_le_bytes()[0];
        self.raw[3] = (value >> 16).to_le_bytes()[0];
        self.raw[4] = (value >> 24).to_le_bytes()[0];
        self.raw[5] = (value >> 32).to_le_bytes()[0];
        self.raw[6] = (value >> 40).to_le_bytes()[0];
        self.raw[7] = (self.raw[7] & 0xe0) | ((value >> 48).to_le_bytes()[0] & 0x1f);
    }
    /// Sets the value of `Wide`.
    #[inline(always)]
    pub fn set_wide(&mut self, value: f64) -> Result<(), CanError> {
        let factor = 0.5_f64;
        let offset = 0_f64;
        let value = (value - offset) / factor;
        if !(value > -8_f64 && value < 9007199254741000_f64) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Halves::MESSAGE_ID,
                signal: Some("Wide"),
            });
        }
        let value = (value + 0.49999999999999994_f64) as u64;
        let value = value.clamp(0, 9007199254740991);
        self.raw[1] = value.to_le_bytes()[0];
        self.raw[2] = (value >> 8).to_le_bytes()[0];
        self.raw[3] = (value >> 16).to_le_bytes()[0];
        self.raw[4] = (value >> 24).to_le_bytes()[0];
        self.raw[5] = (value >> 32).to_le_bytes()[0];
        self.raw[6] = (value >> 40).to_le_bytes()[0];
        self.raw[7] = (self.raw[7] & 0xe0) | ((value >> 48).to_le_bytes()[0] & 0x1f);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for Halves {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for Halves {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for Halves {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("Halves")
                .field("narrow", &self.narrow())
                .field("wide", &self.wide())
                .finish()
        } else {
            f.debug_tuple("Halves").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Halves {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f, "Halves {{ Narrow={:?} Wide={:?} }}", self.narrow(), self.wide(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for Halves {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        Halves::new(
                u.float_in_range(0_f32..=127.5_f32)?,
                u.float_in_range(0_f64..=4503599627370495.5_f64)?,
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// BoolMultiplexor
///
/// - Standard ID: 1350 (0x546)
/// - Size: 2 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct BoolMultiplexor {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 2],
}
impl BoolMultiplexor {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x546).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 2;
    pub const A_MIN: u8 = 0_u8;
    pub const A_MAX: u8 = 255_u8;
    pub const B_MIN: u8 = 0_u8;
    pub const B_MAX: u8 = 255_u8;
    /// Constructs a new `BoolMultiplexor` message from values.
    pub fn new(mux: bool) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 2] };
        res.set_mux(mux)?;
        Ok(res)
    }
    /// Returns the raw `BoolMultiplexor` message payload.
    pub fn raw(&self) -> &[u8; 2] {
        &self.raw
    }
    /// Returns the raw value of `Mux`.
    ///
    /// - Start bit: 0
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn mux_raw_val(&self) -> u8 {
        self.raw[0] & 0x01
    }
    /// Sets the raw value of `Mux`.
    #[allow(dead_code)]
    #[inline(always)]
    fn set_mux_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0xfe) | (value & 0x01);
    }
    /// Selects the active multiplexed sub-message for `Mux`.
    pub fn mux_multiplexed(&self) -> Result<BoolMultiplexorMuxIndex, CanError> {
        match self.mux_raw_val() {
            0 => {
                Ok(
                    BoolMultiplexorMuxIndex::M0(BoolMultiplexorMuxM0 {
                        raw: self.raw,
                    }),
                )
            }
            1 => {
                Ok(
                    BoolMultiplexorMuxIndex::M1(BoolMultiplexorMuxM1 {
                        raw: self.raw,
                    }),
                )
            }
            index => {
                Err(CanError::InvalidMultiplexor {
                    message_id: BoolMultiplexor::MESSAGE_ID,
                    multiplexor: index.into(),
                })
            }
        }
    }
    /// Sets the value of `Mux`.
    #[inline(always)]
    fn set_mux(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[0] = (self.raw[0] & 0xfe) | (value & 0x01);
        Ok(())
    }
    /// Sets the raw value of `Mux` to 0, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m0(&mut self, value: BoolMultiplexorMuxM0) -> Result<(), CanError> {
        self.raw[1] = value.raw[1];
        self.set_mux_raw_val(0);
        Ok(())
    }
    /// Sets the raw value of `Mux` to 1, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m1(&mut self, value: BoolMultiplexorMuxM1) -> Result<(), CanError> {
        self.raw[1] = value.raw[1];
        self.set_mux_raw_val(1);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for BoolMultiplexor {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 2 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 2];
        raw.copy_from_slice(&payload[..2]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for BoolMultiplexor {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for BoolMultiplexor {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("BoolMultiplexor").finish()
        } else {
            f.debug_tuple("BoolMultiplexor").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for BoolMultiplexor {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "BoolMultiplexor {{ }}",);
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for BoolMultiplexor {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        BoolMultiplexor::new(u.int_in_range(0..=1)? == 1)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for multiplexed signal BoolMultiplexor
#[derive(Clone, Copy)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum BoolMultiplexorMuxIndex {
    M0(BoolMultiplexorMuxM0),
    M1(BoolMultiplexorMuxM1),
}
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Copy)]
pub struct BoolMultiplexorMuxM0 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 2],
}
impl Default for BoolMultiplexorMuxM0 {
    fn default() -> Self {
        Self::new()
    }
}
impl BoolMultiplexorMuxM0 {
    pub fn new() -> Self {
        Self { raw: [0x00; 2] }
    }
    /// Returns the value of `A`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn a(&self) -> u8 {
        self.a_raw_val()
    }
    /// Returns the raw value of `A`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn a_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `A`.
    #[inline(always)]
    pub fn set_a_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Sets the value of `A`.
    #[inline(always)]
    pub fn set_a(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BoolMultiplexor::MESSAGE_ID,
                signal: Some("A"),
            });
        }
        self.raw[1] = value;
        Ok(())
    }
}
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Copy)]
pub struct BoolMultiplexorMuxM1 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 2],
}
impl Default for BoolMultiplexorMuxM1 {
    fn default() -> Self {
        Self::new()
    }
}
impl BoolMultiplexorMuxM1 {
    pub fn new() -> Self {
        Self { raw: [0x00; 2] }
    }
    /// Returns the value of `B`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn b(&self) -> u8 {
        self.b_raw_val()
    }
    /// Returns the raw value of `B`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn b_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `B`.
    #[inline(always)]
    pub fn set_b_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Sets the value of `B`.
    #[inline(always)]
    pub fn set_b(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BoolMultiplexor::MESSAGE_ID,
                signal: Some("B"),
            });
        }
        self.raw[1] = value;
        Ok(())
    }
}
/// IntScaledMultiplexor
///
/// - Standard ID: 1351 (0x547)
/// - Size: 2 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct IntScaledMultiplexor {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 2],
}
impl IntScaledMultiplexor {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x547).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 2;
    pub const MUX_MIN: u16 = 0_u16;
    pub const MUX_MAX: u16 = 510_u16;
    pub const A_MIN: u8 = 0_u8;
    pub const A_MAX: u8 = 255_u8;
    pub const B_MIN: u8 = 0_u8;
    pub const B_MAX: u8 = 255_u8;
    /// Constructs a new `IntScaledMultiplexor` message from values.
    pub fn new(mux: u16) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 2] };
        res.set_mux(mux)?;
        Ok(res)
    }
    /// Returns the raw `IntScaledMultiplexor` message payload.
    pub fn raw(&self) -> &[u8; 2] {
        &self.raw
    }
    /// Returns the raw value of `Mux`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn mux_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `Mux`.
    #[allow(dead_code)]
    #[inline(always)]
    fn set_mux_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Selects the active multiplexed sub-message for `Mux`.
    pub fn mux_multiplexed(&self) -> Result<IntScaledMultiplexorMuxIndex, CanError> {
        match self.mux_raw_val() {
            0 => {
                Ok(
                    IntScaledMultiplexorMuxIndex::M0(IntScaledMultiplexorMuxM0 {
                        raw: self.raw,
                    }),
                )
            }
            1 => {
                Ok(
                    IntScaledMultiplexorMuxIndex::M1(IntScaledMultiplexorMuxM1 {
                        raw: self.raw,
                    }),
                )
            }
            index => {
                Err(CanError::InvalidMultiplexor {
                    message_id: IntScaledMultiplexor::MESSAGE_ID,
                    multiplexor: index.into(),
                })
            }
        }
    }
    /// Sets the value of `Mux`.
    #[inline(always)]
    fn set_mux(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u16..=510_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: IntScaledMultiplexor::MESSAGE_ID,
                signal: Some("Mux"),
            });
        }
        let factor = 2;
        let value = value
            .checked_sub(0)
            .map(|v| {
                let round = (v % factor) >= 1;
                v / factor + u16::from(round)
            })
            .filter(|v| (0..=255).contains(v))
            .ok_or(CanError::ParameterOutOfRange {
                message_id: IntScaledMultiplexor::MESSAGE_ID,
                signal: Some("Mux"),
            })?;
        let value = value as u8;
        self.raw[0] = value;
        Ok(())
    }
    /// Sets the raw value of `Mux` to 0, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m0(&mut self, value: IntScaledMultiplexorMuxM0) -> Result<(), CanError> {
        self.raw[1] = value.raw[1];
        self.set_mux_raw_val(0);
        Ok(())
    }
    /// Sets the raw value of `Mux` to 1, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m1(&mut self, value: IntScaledMultiplexorMuxM1) -> Result<(), CanError> {
        self.raw[1] = value.raw[1];
        self.set_mux_raw_val(1);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for IntScaledMultiplexor {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 2 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 2];
        raw.copy_from_slice(&payload[..2]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for IntScaledMultiplexor {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for IntScaledMultiplexor {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("IntScaledMultiplexor").finish()
        } else {
            f.debug_tuple("IntScaledMultiplexor").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for IntScaledMultiplexor {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "IntScaledMultiplexor {{ }}",);
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for IntScaledMultiplexor {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        IntScaledMultiplexor::new(u.int_in_range(0..=510)?)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for multiplexed signal IntScaledMultiplexor
#[derive(Clone, Copy)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum IntScaledMultiplexorMuxIndex {
    M0(IntScaledMultiplexorMuxM0),
    M1(IntScaledMultiplexorMuxM1),
}
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Copy)]
pub struct IntScaledMultiplexorMuxM0 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 2],
}
impl Default for IntScaledMultiplexorMuxM0 {
    fn default() -> Self {
        Self::new()
    }
}
impl IntScaledMultiplexorMuxM0 {
    pub fn new() -> Self {
        Self { raw: [0x00; 2] }
    }
    /// Returns the value of `A`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn a(&self) -> u8 {
        self.a_raw_val()
    }
    /// Returns the raw value of `A`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn a_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `A`.
    #[inline(always)]
    pub fn set_a_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Sets the value of `A`.
    #[inline(always)]
    pub fn set_a(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: IntScaledMultiplexor::MESSAGE_ID,
                signal: Some("A"),
            });
        }
        self.raw[1] = value;
        Ok(())
    }
}
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Copy)]
pub struct IntScaledMultiplexorMuxM1 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 2],
}
impl Default for IntScaledMultiplexorMuxM1 {
    fn default() -> Self {
        Self::new()
    }
}
impl IntScaledMultiplexorMuxM1 {
    pub fn new() -> Self {
        Self { raw: [0x00; 2] }
    }
    /// Returns the value of `B`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn b(&self) -> u8 {
        self.b_raw_val()
    }
    /// Returns the raw value of `B`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn b_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `B`.
    #[inline(always)]
    pub fn set_b_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Sets the value of `B`.
    #[inline(always)]
    pub fn set_b(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: IntScaledMultiplexor::MESSAGE_ID,
                signal: Some("B"),
            });
        }
        self.raw[1] = value;
        Ok(())
    }
}
/// FloatScaledMultiplexor
///
/// - Standard ID: 1352 (0x548)
/// - Size: 2 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct FloatScaledMultiplexor {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 2],
}
impl FloatScaledMultiplexor {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x548).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 2;
    pub const MUX_MIN: f32 = 1_f32;
    pub const MUX_MAX: f32 = 8.5_f32;
    pub const A_MIN: u8 = 0_u8;
    pub const A_MAX: u8 = 255_u8;
    pub const B_MIN: u8 = 0_u8;
    pub const B_MAX: u8 = 255_u8;
    /// Constructs a new `FloatScaledMultiplexor` message from values.
    pub fn new(mux: f32) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 2] };
        res.set_mux(mux)?;
        Ok(res)
    }
    /// Returns the raw `FloatScaledMultiplexor` message payload.
    pub fn raw(&self) -> &[u8; 2] {
        &self.raw
    }
    /// Returns the raw value of `Mux`.
    ///
    /// - Start bit: 0
    /// - Signal size: 4 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn mux_raw_val(&self) -> u8 {
        self.raw[0] & 0x0f
    }
    /// Sets the raw value of `Mux`.
    #[allow(dead_code)]
    #[inline(always)]
    fn set_mux_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0xf0) | (value & 0x0f);
    }
    /// Selects the active multiplexed sub-message for `Mux`.
    pub fn mux_multiplexed(&self) -> Result<FloatScaledMultiplexorMuxIndex, CanError> {
        match self.mux_raw_val() {
            0 => {
                Ok(
                    FloatScaledMultiplexorMuxIndex::M0(FloatScaledMultiplexorMuxM0 {
                        raw: self.raw,
                    }),
                )
            }
            9 => {
                Ok(
                    FloatScaledMultiplexorMuxIndex::M9(FloatScaledMultiplexorMuxM9 {
                        raw: self.raw,
                    }),
                )
            }
            index => {
                Err(CanError::InvalidMultiplexor {
                    message_id: FloatScaledMultiplexor::MESSAGE_ID,
                    multiplexor: index.into(),
                })
            }
        }
    }
    /// Sets the value of `Mux`.
    #[inline(always)]
    fn set_mux(&mut self, value: f32) -> Result<(), CanError> {
        let factor = 0.5_f32;
        let offset = 1_f32;
        let value = (value - offset) / factor;
        if !(value > -0.5_f32 && value < 15.5_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: FloatScaledMultiplexor::MESSAGE_ID,
                signal: Some("Mux"),
            });
        }
        let value = (value + 0.49999997_f32) as u8;
        let value = value.clamp(0, 15);
        self.raw[0] = (self.raw[0] & 0xf0) | (value & 0x0f);
        Ok(())
    }
    /// Sets the raw value of `Mux` to 0, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m0(
        &mut self,
        value: FloatScaledMultiplexorMuxM0,
    ) -> Result<(), CanError> {
        self.raw[1] = value.raw[1];
        self.set_mux_raw_val(0);
        Ok(())
    }
    /// Sets the raw value of `Mux` to 9, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m9(
        &mut self,
        value: FloatScaledMultiplexorMuxM9,
    ) -> Result<(), CanError> {
        self.raw[1] = value.raw[1];
        self.set_mux_raw_val(9);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for FloatScaledMultiplexor {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 2 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 2];
        raw.copy_from_slice(&payload[..2]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for FloatScaledMultiplexor {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for FloatScaledMultiplexor {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("FloatScaledMultiplexor").finish()
        } else {
            f.debug_tuple("FloatScaledMultiplexor").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for FloatScaledMultiplexor {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "FloatScaledMultiplexor {{ }}",);
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for FloatScaledMultiplexor {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        FloatScaledMultiplexor::new(u.float_in_range(1_f32..=8.5_f32)?)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for multiplexed signal FloatScaledMultiplexor
#[derive(Clone, Copy)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum FloatScaledMultiplexorMuxIndex {
    M0(FloatScaledMultiplexorMuxM0),
    M9(FloatScaledMultiplexorMuxM9),
}
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Copy)]
pub struct FloatScaledMultiplexorMuxM0 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 2],
}
impl Default for FloatScaledMultiplexorMuxM0 {
    fn default() -> Self {
        Self::new()
    }
}
impl FloatScaledMultiplexorMuxM0 {
    pub fn new() -> Self {
        Self { raw: [0x00; 2] }
    }
    /// Returns the value of `A`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn a(&self) -> u8 {
        self.a_raw_val()
    }
    /// Returns the raw value of `A`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn a_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `A`.
    #[inline(always)]
    pub fn set_a_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Sets the value of `A`.
    #[inline(always)]
    pub fn set_a(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: FloatScaledMultiplexor::MESSAGE_ID,
                signal: Some("A"),
            });
        }
        self.raw[1] = value;
        Ok(())
    }
}
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Copy)]
pub struct FloatScaledMultiplexorMuxM9 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 2],
}
impl Default for FloatScaledMultiplexorMuxM9 {
    fn default() -> Self {
        Self::new()
    }
}
impl FloatScaledMultiplexorMuxM9 {
    pub fn new() -> Self {
        Self { raw: [0x00; 2] }
    }
    /// Returns the value of `B`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn b(&self) -> u8 {
        self.b_raw_val()
    }
    /// Returns the raw value of `B`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn b_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `B`.
    #[inline(always)]
    pub fn set_b_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Sets the value of `B`.
    #[inline(always)]
    pub fn set_b(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: FloatScaledMultiplexor::MESSAGE_ID,
                signal: Some("B"),
            });
        }
        self.raw[1] = value;
        Ok(())
    }
}
/// BigEndianMultiplexor
///
/// - Standard ID: 1355 (0x54b)
/// - Size: 3 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct BigEndianMultiplexor {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 3],
}
impl BigEndianMultiplexor {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x54b).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 3;
    pub const MUX_MIN: u16 = 0_u16;
    pub const MUX_MAX: u16 = 4095_u16;
    pub const A_MIN: u8 = 0_u8;
    pub const A_MAX: u8 = 255_u8;
    /// Constructs a new `BigEndianMultiplexor` message from values.
    pub fn new(mux: u16) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 3] };
        res.set_mux(mux)?;
        Ok(res)
    }
    /// Returns the raw `BigEndianMultiplexor` message payload.
    pub fn raw(&self) -> &[u8; 3] {
        &self.raw
    }
    /// Returns the raw value of `Mux`.
    ///
    /// - Start bit: 7
    /// - Signal size: 12 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn mux_raw_val(&self) -> u16 {
        (u16::from(self.raw[0]) << 4) | u16::from(self.raw[1] >> 4)
    }
    /// Sets the raw value of `Mux`.
    #[allow(dead_code)]
    #[inline(always)]
    fn set_mux_raw_val(&mut self, value: u16) {
        self.raw[0] = (value >> 4).to_le_bytes()[0];
        self.raw[1] = (self.raw[1] & 0x0f) | ((value.to_le_bytes()[0] << 4) & 0xf0);
    }
    /// Selects the active multiplexed sub-message for `Mux`.
    pub fn mux_multiplexed(&self) -> Result<BigEndianMultiplexorMuxIndex, CanError> {
        match self.mux_raw_val() {
            291 => {
                Ok(
                    BigEndianMultiplexorMuxIndex::M291(BigEndianMultiplexorMuxM291 {
                        raw: self.raw,
                    }),
                )
            }
            index => {
                Err(CanError::InvalidMultiplexor {
                    message_id: BigEndianMultiplexor::MESSAGE_ID,
                    multiplexor: index.into(),
                })
            }
        }
    }
    /// Sets the value of `Mux`.
    #[inline(always)]
    fn set_mux(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u16..=4095_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BigEndianMultiplexor::MESSAGE_ID,
                signal: Some("Mux"),
            });
        }
        if !(0..=4095).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BigEndianMultiplexor::MESSAGE_ID,
                signal: Some("Mux"),
            });
        }
        self.raw[0] = (value >> 4).to_le_bytes()[0];
        self.raw[1] = (self.raw[1] & 0x0f) | ((value.to_le_bytes()[0] << 4) & 0xf0);
        Ok(())
    }
    /// Sets the raw value of `Mux` to 291, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m291(
        &mut self,
        value: BigEndianMultiplexorMuxM291,
    ) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.set_mux_raw_val(291);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for BigEndianMultiplexor {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 3 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 3];
        raw.copy_from_slice(&payload[..3]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for BigEndianMultiplexor {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for BigEndianMultiplexor {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("BigEndianMultiplexor").finish()
        } else {
            f.debug_tuple("BigEndianMultiplexor").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for BigEndianMultiplexor {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "BigEndianMultiplexor {{ }}",);
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for BigEndianMultiplexor {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        BigEndianMultiplexor::new(u.int_in_range(0..=4095)?)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for multiplexed signal BigEndianMultiplexor
#[derive(Clone, Copy)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum BigEndianMultiplexorMuxIndex {
    M291(BigEndianMultiplexorMuxM291),
}
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Copy)]
pub struct BigEndianMultiplexorMuxM291 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 3],
}
impl Default for BigEndianMultiplexorMuxM291 {
    fn default() -> Self {
        Self::new()
    }
}
impl BigEndianMultiplexorMuxM291 {
    pub fn new() -> Self {
        Self { raw: [0x00; 3] }
    }
    /// Returns the value of `A`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn a(&self) -> u8 {
        self.a_raw_val()
    }
    /// Returns the raw value of `A`.
    ///
    /// - Start bit: 23
    /// - Signal size: 8 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn a_raw_val(&self) -> u8 {
        self.raw[2]
    }
    /// Sets the raw value of `A`.
    #[inline(always)]
    pub fn set_a_raw_val(&mut self, value: u8) {
        self.raw[2] = value;
    }
    /// Sets the value of `A`.
    #[inline(always)]
    pub fn set_a(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BigEndianMultiplexor::MESSAGE_ID,
                signal: Some("A"),
            });
        }
        self.raw[2] = value;
        Ok(())
    }
}
/// SignedMultiplexor
///
/// - Standard ID: 1356 (0x54c)
/// - Size: 2 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct SignedMultiplexor {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 2],
}
impl SignedMultiplexor {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x54c).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 2;
    pub const MUX_MIN: i8 = -8_i8;
    pub const MUX_MAX: i8 = 7_i8;
    pub const A_MIN: u8 = 0_u8;
    pub const A_MAX: u8 = 255_u8;
    /// Constructs a new `SignedMultiplexor` message from values.
    pub fn new(mux: i8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 2] };
        res.set_mux(mux)?;
        Ok(res)
    }
    /// Returns the raw `SignedMultiplexor` message payload.
    pub fn raw(&self) -> &[u8; 2] {
        &self.raw
    }
    /// Returns the raw value of `Mux`.
    ///
    /// - Start bit: 0
    /// - Signal size: 4 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn mux_raw_val(&self) -> i8 {
        ((self.raw[0] & 0x0f).cast_signed() << 4) >> 4
    }
    /// Sets the raw value of `Mux`.
    #[allow(dead_code)]
    #[inline(always)]
    fn set_mux_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = (self.raw[0] & 0xf0) | (value & 0x0f);
    }
    /// Selects the active multiplexed sub-message for `Mux`.
    pub fn mux_multiplexed(&self) -> Result<SignedMultiplexorMuxIndex, CanError> {
        match self.mux_raw_val() {
            7 => {
                Ok(
                    SignedMultiplexorMuxIndex::M7(SignedMultiplexorMuxM7 {
                        raw: self.raw,
                    }),
                )
            }
            index => {
                Err(CanError::InvalidMultiplexor {
                    message_id: SignedMultiplexor::MESSAGE_ID,
                    multiplexor: index.into(),
                })
            }
        }
    }
    /// Sets the value of `Mux`.
    #[inline(always)]
    fn set_mux(&mut self, value: i8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(-8_i8..=7_i8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: SignedMultiplexor::MESSAGE_ID,
                signal: Some("Mux"),
            });
        }
        if !(-8..=7).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: SignedMultiplexor::MESSAGE_ID,
                signal: Some("Mux"),
            });
        }
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = (self.raw[0] & 0xf0) | (value & 0x0f);
        Ok(())
    }
    /// Sets the raw value of `Mux` to 7, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m7(&mut self, value: SignedMultiplexorMuxM7) -> Result<(), CanError> {
        self.raw[1] = value.raw[1];
        self.set_mux_raw_val(7);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for SignedMultiplexor {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 2 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 2];
        raw.copy_from_slice(&payload[..2]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for SignedMultiplexor {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for SignedMultiplexor {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("SignedMultiplexor").finish()
        } else {
            f.debug_tuple("SignedMultiplexor").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for SignedMultiplexor {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "SignedMultiplexor {{ }}",);
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for SignedMultiplexor {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        SignedMultiplexor::new(u.int_in_range(-8..=7)?)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for multiplexed signal SignedMultiplexor
#[derive(Clone, Copy)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum SignedMultiplexorMuxIndex {
    M7(SignedMultiplexorMuxM7),
}
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Copy)]
pub struct SignedMultiplexorMuxM7 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 2],
}
impl Default for SignedMultiplexorMuxM7 {
    fn default() -> Self {
        Self::new()
    }
}
impl SignedMultiplexorMuxM7 {
    pub fn new() -> Self {
        Self { raw: [0x00; 2] }
    }
    /// Returns the value of `A`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn a(&self) -> u8 {
        self.a_raw_val()
    }
    /// Returns the raw value of `A`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn a_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `A`.
    #[inline(always)]
    pub fn set_a_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Sets the value of `A`.
    #[inline(always)]
    pub fn set_a(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: SignedMultiplexor::MESSAGE_ID,
                signal: Some("A"),
            });
        }
        self.raw[1] = value;
        Ok(())
    }
}
/// WideMultiplexor
///
/// - Standard ID: 1393 (0x571)
/// - Size: 5 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct WideMultiplexor {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 5],
}
impl WideMultiplexor {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x571).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 5;
    pub const MUX_MIN: u32 = 0_u32;
    pub const MUX_MAX: u32 = 4294967295_u32;
    pub const A_MIN: u8 = 0_u8;
    pub const A_MAX: u8 = 255_u8;
    /// Constructs a new `WideMultiplexor` message from values.
    pub fn new(mux: u32) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 5] };
        res.set_mux(mux)?;
        Ok(res)
    }
    /// Returns the raw `WideMultiplexor` message payload.
    pub fn raw(&self) -> &[u8; 5] {
        &self.raw
    }
    /// Returns the raw value of `Mux`.
    ///
    /// - Start bit: 0
    /// - Signal size: 32 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn mux_raw_val(&self) -> u32 {
        u32::from(self.raw[0]) | (u32::from(self.raw[1]) << 8)
            | (u32::from(self.raw[2]) << 16) | (u32::from(self.raw[3]) << 24)
    }
    /// Sets the raw value of `Mux`.
    #[allow(dead_code)]
    #[inline(always)]
    fn set_mux_raw_val(&mut self, value: u32) {
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
        self.raw[2] = (value >> 16).to_le_bytes()[0];
        self.raw[3] = (value >> 24).to_le_bytes()[0];
    }
    /// Selects the active multiplexed sub-message for `Mux`.
    pub fn mux_multiplexed(&self) -> Result<WideMultiplexorMuxIndex, CanError> {
        match self.mux_raw_val() {
            70000 => {
                Ok(
                    WideMultiplexorMuxIndex::M70000(WideMultiplexorMuxM70000 {
                        raw: self.raw,
                    }),
                )
            }
            index => {
                Err(CanError::InvalidMultiplexor {
                    message_id: WideMultiplexor::MESSAGE_ID,
                    multiplexor: index.into(),
                })
            }
        }
    }
    /// Sets the value of `Mux`.
    #[inline(always)]
    fn set_mux(&mut self, value: u32) -> Result<(), CanError> {
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
        self.raw[2] = (value >> 16).to_le_bytes()[0];
        self.raw[3] = (value >> 24).to_le_bytes()[0];
        Ok(())
    }
    /// Sets the raw value of `Mux` to 70000, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m70000(
        &mut self,
        value: WideMultiplexorMuxM70000,
    ) -> Result<(), CanError> {
        self.raw[4] = value.raw[4];
        self.set_mux_raw_val(70000);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for WideMultiplexor {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 5 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 5];
        raw.copy_from_slice(&payload[..5]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for WideMultiplexor {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for WideMultiplexor {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("WideMultiplexor").finish()
        } else {
            f.debug_tuple("WideMultiplexor").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for WideMultiplexor {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "WideMultiplexor {{ }}",);
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for WideMultiplexor {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        WideMultiplexor::new(u.int_in_range(0..=4294967295)?)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for multiplexed signal WideMultiplexor
#[derive(Clone, Copy)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum WideMultiplexorMuxIndex {
    M70000(WideMultiplexorMuxM70000),
}
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Copy)]
pub struct WideMultiplexorMuxM70000 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 5],
}
impl Default for WideMultiplexorMuxM70000 {
    fn default() -> Self {
        Self::new()
    }
}
impl WideMultiplexorMuxM70000 {
    pub fn new() -> Self {
        Self { raw: [0x00; 5] }
    }
    /// Returns the value of `A`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn a(&self) -> u8 {
        self.a_raw_val()
    }
    /// Returns the raw value of `A`.
    ///
    /// - Start bit: 32
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn a_raw_val(&self) -> u8 {
        self.raw[4]
    }
    /// Sets the raw value of `A`.
    #[inline(always)]
    pub fn set_a_raw_val(&mut self, value: u8) {
        self.raw[4] = value;
    }
    /// Sets the value of `A`.
    #[inline(always)]
    pub fn set_a(&mut self, value: u8) -> Result<(), CanError> {
        self.raw[4] = value;
        Ok(())
    }
}
/// ClashingNames
///
/// - Standard ID: 1353 (0x549)
/// - Size: 3 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct ClashingNames {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 3],
}
impl ClashingNames {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x549).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 3;
    pub const RES_MIN: u8 = 0_u8;
    pub const RES_MAX: u8 = 255_u8;
    pub const U_MIN: u8 = 0_u8;
    pub const U_MAX: u8 = 255_u8;
    pub const ID_MIN: u8 = 0_u8;
    pub const ID_MAX: u8 = 255_u8;
    /// Constructs a new `ClashingNames` message from values.
    pub fn new(res: u8, u: u8, id: u8) -> Result<Self, CanError> {
        let mut res_ = Self { raw: [0x00; 3] };
        res_.set_res(res)?;
        res_.set_u(u)?;
        res_.set_id(id)?;
        Ok(res_)
    }
    /// Returns the raw `ClashingNames` message payload.
    pub fn raw(&self) -> &[u8; 3] {
        &self.raw
    }
    /// Returns the value of `Res`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn res(&self) -> u8 {
        self.res_raw_val()
    }
    /// Returns the raw value of `Res`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn res_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `Res`.
    #[inline(always)]
    pub fn set_res_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Sets the value of `Res`.
    #[inline(always)]
    pub fn set_res(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: ClashingNames::MESSAGE_ID,
                signal: Some("Res"),
            });
        }
        self.raw[0] = value;
        Ok(())
    }
    /// Returns the value of `U`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn u(&self) -> u8 {
        self.u_raw_val()
    }
    /// Returns the raw value of `U`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn u_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `U`.
    #[inline(always)]
    pub fn set_u_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Sets the value of `U`.
    #[inline(always)]
    pub fn set_u(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: ClashingNames::MESSAGE_ID,
                signal: Some("U"),
            });
        }
        self.raw[1] = value;
        Ok(())
    }
    /// Returns the value of `ID`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn id(&self) -> u8 {
        self.id_raw_val()
    }
    /// Returns the raw value of `ID`.
    ///
    /// - Start bit: 16
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn id_raw_val(&self) -> u8 {
        self.raw[2]
    }
    /// Sets the raw value of `ID`.
    #[inline(always)]
    pub fn set_id_raw_val(&mut self, value: u8) {
        self.raw[2] = value;
    }
    /// Sets the value of `ID`.
    #[inline(always)]
    pub fn set_id(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: ClashingNames::MESSAGE_ID,
                signal: Some("ID"),
            });
        }
        self.raw[2] = value;
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for ClashingNames {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 3 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 3];
        raw.copy_from_slice(&payload[..3]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for ClashingNames {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for ClashingNames {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("ClashingNames")
                .field("res", &self.res())
                .field("u", &self.u())
                .field("id", &self.id())
                .finish()
        } else {
            f.debug_tuple("ClashingNames").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for ClashingNames {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f, "ClashingNames {{ Res={:?} U={:?} ID={:?} }}", self.res(), self.u(), self
            .id(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for ClashingNames {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        ClashingNames::new(
                u.int_in_range(0..=255)?,
                u.int_in_range(0..=255)?,
                u.int_in_range(0..=255)?,
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// SingleBits
///
/// - Standard ID: 1363 (0x553)
/// - Size: 1 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct SingleBits {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 1],
}
impl SingleBits {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x553).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 1;
    /// Constructs a new `SingleBits` message from values.
    pub fn new(
        inverted_phys_val: bool,
        inverted_enum: SingleBitsInvertedEnum,
        signed_bit: bool,
        signed_enum: SingleBitsSignedEnum,
        signed_inverted_phys_val: bool,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 1] };
        res.set_inverted_phys_val(inverted_phys_val)?;
        res.set_inverted_enum(inverted_enum)?;
        res.set_signed_bit(signed_bit)?;
        res.set_signed_enum(signed_enum)?;
        res.set_signed_inverted_phys_val(signed_inverted_phys_val)?;
        Ok(res)
    }
    /// Returns the raw `SingleBits` message payload.
    pub fn raw(&self) -> &[u8; 1] {
        &self.raw
    }
    /// Returns the physical value of `Inverted`.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: -1
    /// - Offset: 1
    #[inline(always)]
    pub fn inverted_phys_val(&self) -> bool {
        self.inverted_raw_val() == 0
    }
    /// Returns the raw value of `Inverted`.
    ///
    /// - Start bit: 0
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn inverted_raw_val(&self) -> u8 {
        self.raw[0] & 0x01
    }
    /// Sets the raw value of `Inverted`.
    #[inline(always)]
    pub fn set_inverted_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0xfe) | (value & 0x01);
    }
    /// Sets the physical value of `Inverted`.
    #[inline(always)]
    pub fn set_inverted_phys_val(&mut self, value: bool) -> Result<(), CanError> {
        let value = !value as u8;
        self.raw[0] = (self.raw[0] & 0xfe) | (value & 0x01);
        Ok(())
    }
    /// Returns the value of `InvertedEnum`.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn inverted_enum(&self) -> SingleBitsInvertedEnum {
        match self.inverted_enum_raw_val() {
            0 => SingleBitsInvertedEnum::Active,
            1 => SingleBitsInvertedEnum::Idle,
            _ => SingleBitsInvertedEnum::Other(self.inverted_enum_phys_val()),
        }
    }
    /// Returns the physical value of `InvertedEnum`, even if the raw value has a description.
    ///
    /// - Factor: -1
    /// - Offset: 1
    #[inline(always)]
    pub fn inverted_enum_phys_val(&self) -> bool {
        self.inverted_enum_raw_val() == 0
    }
    /// Returns the raw value of `InvertedEnum`.
    ///
    /// - Start bit: 1
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn inverted_enum_raw_val(&self) -> u8 {
        (self.raw[0] >> 1) & 0x01
    }
    /// Sets the raw value of `InvertedEnum`.
    #[inline(always)]
    pub fn set_inverted_enum_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0xfd) | ((value << 1) & 0x02);
    }
    /// Sets the value of `InvertedEnum`.
    #[inline(always)]
    pub fn set_inverted_enum(
        &mut self,
        value: SingleBitsInvertedEnum,
    ) -> Result<(), CanError> {
        let value = match value {
            SingleBitsInvertedEnum::Active => 0,
            SingleBitsInvertedEnum::Idle => 1,
            SingleBitsInvertedEnum::Other(v) => return self.set_inverted_enum_phys_val(v),
        };
        self.set_inverted_enum_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `InvertedEnum`.
    #[inline(always)]
    pub fn set_inverted_enum_phys_val(&mut self, value: bool) -> Result<(), CanError> {
        let value = !value as u8;
        self.raw[0] = (self.raw[0] & 0xfd) | ((value << 1) & 0x02);
        Ok(())
    }
    /// Returns the value of `SignedBit`.
    ///
    /// - Min: -1
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn signed_bit(&self) -> bool {
        self.signed_bit_raw_val() != 0
    }
    /// Returns the raw value of `SignedBit`.
    ///
    /// - Start bit: 2
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn signed_bit_raw_val(&self) -> i8 {
        (((self.raw[0] >> 2) & 0x01).cast_signed() << 7) >> 7
    }
    /// Sets the raw value of `SignedBit`.
    #[inline(always)]
    pub fn set_signed_bit_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = (self.raw[0] & 0xfb) | ((value << 2) & 0x04);
    }
    /// Sets the value of `SignedBit`.
    #[inline(always)]
    pub fn set_signed_bit(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = (self.raw[0] & 0xfb) | ((value << 2) & 0x04);
        Ok(())
    }
    /// Returns the value of `SignedEnum`.
    ///
    /// - Min: -1
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn signed_enum(&self) -> SingleBitsSignedEnum {
        match self.signed_enum_raw_val() {
            -1 => SingleBitsSignedEnum::On,
            0 => SingleBitsSignedEnum::Off,
            _ => SingleBitsSignedEnum::Other(self.signed_enum_phys_val()),
        }
    }
    /// Returns the physical value of `SignedEnum`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn signed_enum_phys_val(&self) -> bool {
        self.signed_enum_raw_val() != 0
    }
    /// Returns the raw value of `SignedEnum`.
    ///
    /// - Start bit: 3
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn signed_enum_raw_val(&self) -> i8 {
        (((self.raw[0] >> 3) & 0x01).cast_signed() << 7) >> 7
    }
    /// Sets the raw value of `SignedEnum`.
    #[inline(always)]
    pub fn set_signed_enum_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = (self.raw[0] & 0xf7) | ((value << 3) & 0x08);
    }
    /// Sets the value of `SignedEnum`.
    #[inline(always)]
    pub fn set_signed_enum(
        &mut self,
        value: SingleBitsSignedEnum,
    ) -> Result<(), CanError> {
        let value = match value {
            SingleBitsSignedEnum::On => -1,
            SingleBitsSignedEnum::Off => 0,
            SingleBitsSignedEnum::Other(v) => return self.set_signed_enum_phys_val(v),
        };
        self.set_signed_enum_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `SignedEnum`.
    #[inline(always)]
    pub fn set_signed_enum_phys_val(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = (self.raw[0] & 0xf7) | ((value << 3) & 0x08);
        Ok(())
    }
    /// Returns the physical value of `SignedInverted`.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 1
    #[inline(always)]
    pub fn signed_inverted_phys_val(&self) -> bool {
        self.signed_inverted_raw_val() == 0
    }
    /// Returns the raw value of `SignedInverted`.
    ///
    /// - Start bit: 4
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn signed_inverted_raw_val(&self) -> i8 {
        (((self.raw[0] >> 4) & 0x01).cast_signed() << 7) >> 7
    }
    /// Sets the raw value of `SignedInverted`.
    #[inline(always)]
    pub fn set_signed_inverted_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = (self.raw[0] & 0xef) | ((value << 4) & 0x10);
    }
    /// Sets the physical value of `SignedInverted`.
    #[inline(always)]
    pub fn set_signed_inverted_phys_val(&mut self, value: bool) -> Result<(), CanError> {
        let value = !value as u8;
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = (self.raw[0] & 0xef) | ((value << 4) & 0x10);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for SingleBits {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 1 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 1];
        raw.copy_from_slice(&payload[..1]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for SingleBits {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for SingleBits {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("SingleBits")
                .field("inverted", &self.inverted_phys_val())
                .field("inverted_enum", &self.inverted_enum())
                .field("signed_bit", &self.signed_bit())
                .field("signed_enum", &self.signed_enum())
                .field("signed_inverted", &self.signed_inverted_phys_val())
                .finish()
        } else {
            f.debug_tuple("SingleBits").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for SingleBits {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "SingleBits {{ Inverted={:?} InvertedEnum={:?} SignedBit={:?} SignedEnum={:?} SignedInverted={:?} }}",
            self.inverted_phys_val(), self.inverted_enum(), self.signed_bit(), self
            .signed_enum(), self.signed_inverted_phys_val(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for SingleBits {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        SingleBits::new(
                u.int_in_range(0..=1)? == 1,
                SingleBitsInvertedEnum::Other(u.int_in_range(0..=1)? == 1),
                u.int_in_range(0..=1)? == 1,
                SingleBitsSignedEnum::Other(u.int_in_range(0..=1)? == 1),
                u.int_in_range(0..=1)? == 1,
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for InvertedEnum
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum SingleBitsInvertedEnum {
    Active,
    Idle,
    /// The physical value, if the raw value has no description.
    Other(bool),
}
impl SingleBitsInvertedEnum {
    /// Returns the physical value of `InvertedEnum`.
    pub fn phys_val(self) -> bool {
        match self {
            SingleBitsInvertedEnum::Active => true,
            SingleBitsInvertedEnum::Idle => false,
            SingleBitsInvertedEnum::Other(x) => x,
        }
    }
}
/// Defined values for SignedEnum
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum SingleBitsSignedEnum {
    On,
    Off,
    /// The physical value, if the raw value has no description.
    Other(bool),
}
impl From<SingleBitsSignedEnum> for bool {
    fn from(val: SingleBitsSignedEnum) -> bool {
        match val {
            SingleBitsSignedEnum::On => true,
            SingleBitsSignedEnum::Off => false,
            SingleBitsSignedEnum::Other(x) => x,
        }
    }
}
/// ScaledBits
///
/// - Standard ID: 1394 (0x572)
/// - Size: 1 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct ScaledBits {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 1],
}
impl ScaledBits {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x572).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 1;
    pub const ONE_OR_TWO_MIN: u8 = 1_u8;
    pub const ONE_OR_TWO_MAX: u8 = 2_u8;
    pub const PERCENT_MIN: u8 = 0_u8;
    pub const PERCENT_MAX: u8 = 100_u8;
    pub const TENTH_MIN: f32 = -0.5_f32;
    pub const TENTH_MAX: f32 = -0.4_f32;
    /// Constructs a new `ScaledBits` message from values.
    pub fn new(one_or_two: u8, percent: u8, tenth: f32) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 1] };
        res.set_one_or_two(one_or_two)?;
        res.set_percent(percent)?;
        res.set_tenth(tenth)?;
        Ok(res)
    }
    /// Returns the raw `ScaledBits` message payload.
    pub fn raw(&self) -> &[u8; 1] {
        &self.raw
    }
    /// Returns the value of `OneOrTwo`.
    ///
    /// - Min: 1
    /// - Max: 2
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: -1
    /// - Offset: 1
    #[inline(always)]
    pub fn one_or_two(&self) -> u8 {
        let signal = ((self.raw[0] & 0x01).cast_signed() << 7) >> 7;
        let factor = -1;
        (i16::from(signal).saturating_mul(factor).saturating_add(1)) as u8
    }
    /// Returns the raw value of `OneOrTwo`.
    ///
    /// - Start bit: 0
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn one_or_two_raw_val(&self) -> i8 {
        ((self.raw[0] & 0x01).cast_signed() << 7) >> 7
    }
    /// Sets the raw value of `OneOrTwo`.
    #[inline(always)]
    pub fn set_one_or_two_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = (self.raw[0] & 0xfe) | (value & 0x01);
    }
    /// Sets the value of `OneOrTwo`.
    #[inline(always)]
    pub fn set_one_or_two(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(1_u8..=2_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: ScaledBits::MESSAGE_ID,
                signal: Some("OneOrTwo"),
            });
        }
        let value = i16::from(value);
        let factor = -1;
        let value = value
            .checked_sub(1)
            .and_then(|v| v.checked_div(factor))
            .filter(|v| (-1..=0).contains(v))
            .ok_or(CanError::ParameterOutOfRange {
                message_id: ScaledBits::MESSAGE_ID,
                signal: Some("OneOrTwo"),
            })?;
        let value = value as i8;
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = (self.raw[0] & 0xfe) | (value & 0x01);
        Ok(())
    }
    /// Returns the value of `Percent`.
    ///
    /// - Min: 0
    /// - Max: 100
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 100
    /// - Offset: 0
    #[inline(always)]
    pub fn percent(&self) -> u8 {
        let signal = (self.raw[0] >> 1) & 0x01;
        let factor = 100;
        signal.saturating_mul(factor).saturating_add(0)
    }
    /// Returns the raw value of `Percent`.
    ///
    /// - Start bit: 1
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn percent_raw_val(&self) -> u8 {
        (self.raw[0] >> 1) & 0x01
    }
    /// Sets the raw value of `Percent`.
    #[inline(always)]
    pub fn set_percent_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0xfd) | ((value << 1) & 0x02);
    }
    /// Sets the value of `Percent`.
    #[inline(always)]
    pub fn set_percent(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=100_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: ScaledBits::MESSAGE_ID,
                signal: Some("Percent"),
            });
        }
        let factor = 100;
        let value = value
            .checked_sub(0)
            .map(|v| {
                let round = (v % factor) >= 50;
                v / factor + u8::from(round)
            })
            .filter(|v| (0..=1).contains(v))
            .ok_or(CanError::ParameterOutOfRange {
                message_id: ScaledBits::MESSAGE_ID,
                signal: Some("Percent"),
            })?;
        self.raw[0] = (self.raw[0] & 0xfd) | ((value << 1) & 0x02);
        Ok(())
    }
    /// Returns the value of `Tenth`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 0.1
    /// - Offset: -0.5
    #[inline(always)]
    pub fn tenth(&self) -> f32 {
        let signal = (self.raw[0] >> 2) & 0x01;
        let factor = 0.1_f32;
        let offset = -0.5_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `Tenth`.
    ///
    /// - Start bit: 2
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn tenth_raw_val(&self) -> u8 {
        (self.raw[0] >> 2) & 0x01
    }
    /// Sets the raw value of `Tenth`.
    #[inline(always)]
    pub fn set_tenth_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0xfb) | ((value << 2) & 0x04);
    }
    /// Sets the value of `Tenth`.
    #[inline(always)]
    pub fn set_tenth(&mut self, value: f32) -> Result<(), CanError> {
        let factor = 0.1_f32;
        let offset = -0.5_f32;
        let value = (value - offset) / factor;
        if !(value > -0.5_f32 && value < 1.5_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: ScaledBits::MESSAGE_ID,
                signal: Some("Tenth"),
            });
        }
        let value = (value + 0.49999997_f32) as u8;
        let value = value.clamp(0, 1);
        self.raw[0] = (self.raw[0] & 0xfb) | ((value << 2) & 0x04);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for ScaledBits {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 1 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 1];
        raw.copy_from_slice(&payload[..1]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for ScaledBits {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for ScaledBits {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("ScaledBits")
                .field("one_or_two", &self.one_or_two())
                .field("percent", &self.percent())
                .field("tenth", &self.tenth())
                .finish()
        } else {
            f.debug_tuple("ScaledBits").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for ScaledBits {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f, "ScaledBits {{ OneOrTwo={:?} Percent={:?} Tenth={:?} }}", self
            .one_or_two(), self.percent(), self.tenth(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for ScaledBits {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        ScaledBits::new(
                u.int_in_range(1..=2)?,
                u.int_in_range(0..=100)?,
                u.float_in_range(-0.5_f32..=-0.4_f32)?,
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// ScaledEnums
///
/// - Standard ID: 1354 (0x54a)
/// - Size: 5 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct ScaledEnums {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 5],
}
impl ScaledEnums {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x54a).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 5;
    pub const HALF_MIN: f32 = 0_f32;
    pub const HALF_MAX: f32 = 100_f32;
    pub const TENTH_MIN: f32 = -5_f32;
    pub const TENTH_MAX: f32 = 20.5_f32;
    pub const DOUBLE_MIN: u16 = 10_u16;
    pub const DOUBLE_MAX: u16 = 500_u16;
    pub const SIGNED_MIN: i8 = -100_i8;
    pub const SIGNED_MAX: i8 = 100_i8;
    pub const BITS_MIN: u8 = 0_u8;
    pub const BITS_MAX: u8 = 1_u8;
    pub const SHIFTED_MIN: i8 = 0_i8;
    pub const SHIFTED_MAX: i8 = 10_i8;
    /// Constructs a new `ScaledEnums` message from values.
    pub fn new(
        half: ScaledEnumsHalf,
        tenth: ScaledEnumsTenth,
        double: ScaledEnumsDouble,
        signed: ScaledEnumsSigned,
        bits: ScaledEnumsBits,
        shifted: ScaledEnumsShifted,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 5] };
        res.set_half(half)?;
        res.set_tenth(tenth)?;
        res.set_double(double)?;
        res.set_signed(signed)?;
        res.set_bits(bits)?;
        res.set_shifted(shifted)?;
        Ok(res)
    }
    /// Returns the raw `ScaledEnums` message payload.
    pub fn raw(&self) -> &[u8; 5] {
        &self.raw
    }
    /// Returns the value of `Half`.
    ///
    /// - Min: 0
    /// - Max: 100
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn half(&self) -> ScaledEnumsHalf {
        match self.half_raw_val() {
            0 => ScaledEnumsHalf::Off,
            2 => ScaledEnumsHalf::On,
            4 => ScaledEnumsHalf::Max,
            255 => ScaledEnumsHalf::Invalid,
            _ => ScaledEnumsHalf::Other(self.half_phys_val()),
        }
    }
    /// Returns the physical value of `Half`, even if the raw value has a description.
    ///
    /// - Factor: 0.5
    /// - Offset: 0
    #[inline(always)]
    pub fn half_phys_val(&self) -> f32 {
        let signal = self.raw[0];
        let factor = 0.5_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `Half`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn half_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `Half`.
    #[inline(always)]
    pub fn set_half_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Sets the value of `Half`.
    #[inline(always)]
    pub fn set_half(&mut self, value: ScaledEnumsHalf) -> Result<(), CanError> {
        let value = match value {
            ScaledEnumsHalf::Off => 0,
            ScaledEnumsHalf::On => 2,
            ScaledEnumsHalf::Max => 4,
            ScaledEnumsHalf::Invalid => 255,
            ScaledEnumsHalf::Other(v) => return self.set_half_phys_val(v),
        };
        self.set_half_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `Half`.
    #[inline(always)]
    pub fn set_half_phys_val(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_f32..=100_f32).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: ScaledEnums::MESSAGE_ID,
                signal: Some("Half"),
            });
        }
        let factor = 0.5_f32;
        let offset = 0_f32;
        let value = (value - offset) / factor;
        if !(value > -0.5_f32 && value < 255.5_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: ScaledEnums::MESSAGE_ID,
                signal: Some("Half"),
            });
        }
        let value = (value + 0.49999997_f32) as u8;
        self.raw[0] = value;
        Ok(())
    }
    /// Returns the value of `Tenth`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn tenth(&self) -> ScaledEnumsTenth {
        match self.tenth_raw_val() {
            v @ (3 | 7) => ScaledEnumsTenth::Reserved(v),
            8 => ScaledEnumsTenth::On,
            _ => ScaledEnumsTenth::Other(self.tenth_phys_val()),
        }
    }
    /// Returns the physical value of `Tenth`, even if the raw value has a description.
    ///
    /// - Factor: 0.1
    /// - Offset: -5
    #[inline(always)]
    pub fn tenth_phys_val(&self) -> f32 {
        let signal = self.raw[1];
        let factor = 0.1_f32;
        let offset = -5_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `Tenth`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn tenth_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `Tenth`.
    #[inline(always)]
    pub fn set_tenth_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Sets the value of `Tenth`.
    #[inline(always)]
    pub fn set_tenth(&mut self, value: ScaledEnumsTenth) -> Result<(), CanError> {
        let value = match value {
            ScaledEnumsTenth::Reserved(v @ (3 | 7)) => v,
            ScaledEnumsTenth::Reserved(_) => {
                return Err(CanError::ParameterOutOfRange {
                    message_id: ScaledEnums::MESSAGE_ID,
                    signal: Some("Tenth"),
                });
            }
            ScaledEnumsTenth::On => 8,
            ScaledEnumsTenth::Other(v) => return self.set_tenth_phys_val(v),
        };
        self.set_tenth_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `Tenth`.
    #[inline(always)]
    pub fn set_tenth_phys_val(&mut self, value: f32) -> Result<(), CanError> {
        let factor = 0.1_f32;
        let offset = -5_f32;
        let value = (value - offset) / factor;
        if !(value > -0.5_f32 && value < 255.5_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: ScaledEnums::MESSAGE_ID,
                signal: Some("Tenth"),
            });
        }
        let value = (value + 0.49999997_f32) as u8;
        self.raw[1] = value;
        Ok(())
    }
    /// Returns the value of `Double`.
    ///
    /// - Min: 10
    /// - Max: 500
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn double(&self) -> ScaledEnumsDouble {
        match self.double_raw_val() {
            0 => ScaledEnumsDouble::Off,
            1 => ScaledEnumsDouble::On,
            v @ (254 | 255) => ScaledEnumsDouble::Reserved(v),
            _ => ScaledEnumsDouble::Other(self.double_phys_val()),
        }
    }
    /// Returns the physical value of `Double`, even if the raw value has a description.
    ///
    /// - Factor: 2
    /// - Offset: 10
    #[inline(always)]
    pub fn double_phys_val(&self) -> u16 {
        let signal = self.raw[2];
        let factor = 2;
        u16::from(signal).saturating_mul(factor).saturating_add(10)
    }
    /// Returns the raw value of `Double`.
    ///
    /// - Start bit: 16
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn double_raw_val(&self) -> u8 {
        self.raw[2]
    }
    /// Sets the raw value of `Double`.
    #[inline(always)]
    pub fn set_double_raw_val(&mut self, value: u8) {
        self.raw[2] = value;
    }
    /// Sets the value of `Double`.
    #[inline(always)]
    pub fn set_double(&mut self, value: ScaledEnumsDouble) -> Result<(), CanError> {
        let value = match value {
            ScaledEnumsDouble::Off => 0,
            ScaledEnumsDouble::On => 1,
            ScaledEnumsDouble::Reserved(v @ (254 | 255)) => v,
            ScaledEnumsDouble::Reserved(_) => {
                return Err(CanError::ParameterOutOfRange {
                    message_id: ScaledEnums::MESSAGE_ID,
                    signal: Some("Double"),
                });
            }
            ScaledEnumsDouble::Other(v) => return self.set_double_phys_val(v),
        };
        self.set_double_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `Double`.
    #[inline(always)]
    pub fn set_double_phys_val(&mut self, value: u16) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(10_u16..=500_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: ScaledEnums::MESSAGE_ID,
                signal: Some("Double"),
            });
        }
        let factor = 2;
        let value = value
            .checked_sub(10)
            .map(|v| {
                let round = (v % factor) >= 1;
                v / factor + u16::from(round)
            })
            .filter(|v| (0..=255).contains(v))
            .ok_or(CanError::ParameterOutOfRange {
                message_id: ScaledEnums::MESSAGE_ID,
                signal: Some("Double"),
            })?;
        let value = value as u8;
        self.raw[2] = value;
        Ok(())
    }
    /// Returns the value of `Signed`.
    ///
    /// - Min: -100
    /// - Max: 100
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn signed(&self) -> ScaledEnumsSigned {
        match self.signed_raw_val() {
            -2 => ScaledEnumsSigned::Low,
            1 => ScaledEnumsSigned::On,
            -1 => ScaledEnumsSigned::Invalid,
            _ => ScaledEnumsSigned::Other(self.signed_phys_val()),
        }
    }
    /// Returns the physical value of `Signed`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn signed_phys_val(&self) -> i8 {
        self.signed_raw_val()
    }
    /// Returns the raw value of `Signed`.
    ///
    /// - Start bit: 24
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn signed_raw_val(&self) -> i8 {
        self.raw[3].cast_signed()
    }
    /// Sets the raw value of `Signed`.
    #[inline(always)]
    pub fn set_signed_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[3] = value;
    }
    /// Sets the value of `Signed`.
    #[inline(always)]
    pub fn set_signed(&mut self, value: ScaledEnumsSigned) -> Result<(), CanError> {
        let value = match value {
            ScaledEnumsSigned::Low => -2,
            ScaledEnumsSigned::On => 1,
            ScaledEnumsSigned::Invalid => -1,
            ScaledEnumsSigned::Other(v) => return self.set_signed_phys_val(v),
        };
        self.set_signed_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `Signed`.
    #[inline(always)]
    pub fn set_signed_phys_val(&mut self, value: i8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(-100_i8..=100_i8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: ScaledEnums::MESSAGE_ID,
                signal: Some("Signed"),
            });
        }
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[3] = value;
        Ok(())
    }
    /// Returns the value of `Bits`.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn bits(&self) -> ScaledEnumsBits {
        match self.bits_raw_val() {
            3 => ScaledEnumsBits::Invalid,
            2 => ScaledEnumsBits::On,
            _ => ScaledEnumsBits::Other(self.bits_phys_val()),
        }
    }
    /// Returns the physical value of `Bits`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bits_phys_val(&self) -> u8 {
        self.bits_raw_val()
    }
    /// Returns the raw value of `Bits`.
    ///
    /// - Start bit: 32
    /// - Signal size: 2 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bits_raw_val(&self) -> u8 {
        self.raw[4] & 0x03
    }
    /// Sets the raw value of `Bits`.
    #[inline(always)]
    pub fn set_bits_raw_val(&mut self, value: u8) {
        self.raw[4] = (self.raw[4] & 0xfc) | (value & 0x03);
    }
    /// Sets the value of `Bits`.
    #[inline(always)]
    pub fn set_bits(&mut self, value: ScaledEnumsBits) -> Result<(), CanError> {
        let value = match value {
            ScaledEnumsBits::Invalid => 3,
            ScaledEnumsBits::On => 2,
            ScaledEnumsBits::Other(v) => return self.set_bits_phys_val(v),
        };
        self.set_bits_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `Bits`.
    #[inline(always)]
    pub fn set_bits_phys_val(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=1_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: ScaledEnums::MESSAGE_ID,
                signal: Some("Bits"),
            });
        }
        if !(0..=3).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: ScaledEnums::MESSAGE_ID,
                signal: Some("Bits"),
            });
        }
        self.raw[4] = (self.raw[4] & 0xfc) | (value & 0x03);
        Ok(())
    }
    /// Returns the value of `Shifted`.
    ///
    /// - Min: 0
    /// - Max: 10
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn shifted(&self) -> ScaledEnumsShifted {
        match self.shifted_raw_val() {
            0 => ScaledEnumsShifted::Off,
            1 => ScaledEnumsShifted::On,
            63 => ScaledEnumsShifted::Invalid,
            _ => ScaledEnumsShifted::Other(self.shifted_phys_val()),
        }
    }
    /// Returns the physical value of `Shifted`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: -3
    #[inline(always)]
    pub fn shifted_phys_val(&self) -> i8 {
        let signal = self.raw[4] >> 2;
        let factor = 1;
        signal.cast_signed().saturating_mul(factor).saturating_sub(3)
    }
    /// Returns the raw value of `Shifted`.
    ///
    /// - Start bit: 34
    /// - Signal size: 6 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn shifted_raw_val(&self) -> u8 {
        self.raw[4] >> 2
    }
    /// Sets the raw value of `Shifted`.
    #[inline(always)]
    pub fn set_shifted_raw_val(&mut self, value: u8) {
        self.raw[4] = (self.raw[4] & 0x03) | ((value << 2) & 0xfc);
    }
    /// Sets the value of `Shifted`.
    #[inline(always)]
    pub fn set_shifted(&mut self, value: ScaledEnumsShifted) -> Result<(), CanError> {
        let value = match value {
            ScaledEnumsShifted::Off => 0,
            ScaledEnumsShifted::On => 1,
            ScaledEnumsShifted::Invalid => 63,
            ScaledEnumsShifted::Other(v) => return self.set_shifted_phys_val(v),
        };
        self.set_shifted_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `Shifted`.
    #[inline(always)]
    pub fn set_shifted_phys_val(&mut self, value: i8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_i8..=10_i8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: ScaledEnums::MESSAGE_ID,
                signal: Some("Shifted"),
            });
        }
        let factor = 1;
        let value = value
            .checked_add(3)
            .and_then(|v| v.checked_div(factor))
            .filter(|v| (0..=63).contains(v))
            .ok_or(CanError::ParameterOutOfRange {
                message_id: ScaledEnums::MESSAGE_ID,
                signal: Some("Shifted"),
            })?;
        let value = value as u8;
        self.raw[4] = (self.raw[4] & 0x03) | ((value << 2) & 0xfc);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for ScaledEnums {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 5 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 5];
        raw.copy_from_slice(&payload[..5]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for ScaledEnums {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for ScaledEnums {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("ScaledEnums")
                .field("half", &self.half())
                .field("tenth", &self.tenth())
                .field("double", &self.double())
                .field("signed", &self.signed())
                .field("bits", &self.bits())
                .field("shifted", &self.shifted())
                .finish()
        } else {
            f.debug_tuple("ScaledEnums").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for ScaledEnums {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "ScaledEnums {{ Half={:?} Tenth={:?} Double={:?} Signed={:?} Bits={:?} Shifted={:?} }}",
            self.half(), self.tenth(), self.double(), self.signed(), self.bits(), self
            .shifted(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for ScaledEnums {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        ScaledEnums::new(
                ScaledEnumsHalf::Other(u.float_in_range(0_f32..=100_f32)?),
                ScaledEnumsTenth::Other(u.float_in_range(-5_f32..=20.5_f32)?),
                ScaledEnumsDouble::Other(u.int_in_range(10..=500)?),
                ScaledEnumsSigned::Other(u.int_in_range(-100..=100)?),
                ScaledEnumsBits::Other(u.int_in_range(0..=1)?),
                ScaledEnumsShifted::Other(u.int_in_range(0..=10)?),
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for Half
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum ScaledEnumsHalf {
    Off,
    On,
    Max,
    Invalid,
    /// The physical value, if the raw value has no description.
    Other(f32),
}
impl ScaledEnumsHalf {
    /// Returns the physical value of `Half`.
    pub fn phys_val(self) -> f32 {
        let signal: u8 = match self {
            ScaledEnumsHalf::Off => 0,
            ScaledEnumsHalf::On => 2,
            ScaledEnumsHalf::Max => 4,
            ScaledEnumsHalf::Invalid => 255,
            ScaledEnumsHalf::Other(x) => return x,
        };
        let factor = 0.5_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
}
/// Defined values for Tenth
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum ScaledEnumsTenth {
    /// The raw value, because several values have this description.
    Reserved(u8),
    On,
    /// The physical value, if the raw value has no description.
    Other(f32),
}
impl ScaledEnumsTenth {
    /// Returns the physical value of `Tenth`.
    pub fn phys_val(self) -> f32 {
        let signal: u8 = match self {
            ScaledEnumsTenth::Reserved(v) => v,
            ScaledEnumsTenth::On => 8,
            ScaledEnumsTenth::Other(x) => return x,
        };
        let factor = 0.1_f32;
        let offset = -5_f32;
        (signal as f32) * factor + offset
    }
}
/// Defined values for Double
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum ScaledEnumsDouble {
    Off,
    On,
    /// The raw value, because several values have this description.
    Reserved(u8),
    /// The physical value, if the raw value has no description.
    Other(u16),
}
impl ScaledEnumsDouble {
    /// Returns the physical value of `Double`.
    pub fn phys_val(self) -> u16 {
        let signal: u8 = match self {
            ScaledEnumsDouble::Off => 0,
            ScaledEnumsDouble::On => 1,
            ScaledEnumsDouble::Reserved(v) => v,
            ScaledEnumsDouble::Other(x) => return x,
        };
        let factor = 2;
        u16::from(signal).saturating_mul(factor).saturating_add(10)
    }
}
/// Defined values for Signed
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum ScaledEnumsSigned {
    Low,
    On,
    Invalid,
    /// The physical value, if the raw value has no description.
    Other(i8),
}
impl From<ScaledEnumsSigned> for i8 {
    fn from(val: ScaledEnumsSigned) -> i8 {
        match val {
            ScaledEnumsSigned::Low => -2,
            ScaledEnumsSigned::On => 1,
            ScaledEnumsSigned::Invalid => -1,
            ScaledEnumsSigned::Other(x) => x,
        }
    }
}
/// Defined values for Shifted
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum ScaledEnumsShifted {
    Off,
    On,
    Invalid,
    /// The physical value, if the raw value has no description.
    Other(i8),
}
impl ScaledEnumsShifted {
    /// Returns the physical value of `Shifted`.
    pub fn phys_val(self) -> i8 {
        let signal: u8 = match self {
            ScaledEnumsShifted::Off => 0,
            ScaledEnumsShifted::On => 1,
            ScaledEnumsShifted::Invalid => 63,
            ScaledEnumsShifted::Other(x) => return x,
        };
        let factor = 1;
        signal.cast_signed().saturating_mul(factor).saturating_sub(3)
    }
}
/// Defined values for Bits
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum ScaledEnumsBits {
    Invalid,
    On,
    /// The physical value, if the raw value has no description.
    Other(u8),
}
impl From<ScaledEnumsBits> for u8 {
    fn from(val: ScaledEnumsBits) -> u8 {
        match val {
            ScaledEnumsBits::Invalid => 3,
            ScaledEnumsBits::On => 2,
            ScaledEnumsBits::Other(x) => x,
        }
    }
}
/// UnusualEnums
///
/// - Standard ID: 1364 (0x554)
/// - Size: 10 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct UnusualEnums {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 10],
}
impl UnusualEnums {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x554).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 10;
    pub const UNDESCRIBED_MIN: u8 = 0_u8;
    pub const UNDESCRIBED_MAX: u8 = 3_u8;
    pub const NEGATED_MIN: i16 = -250_i16;
    pub const NEGATED_MAX: i16 = 0_i16;
    pub const WIDE_MIN: i64 = -9223372036854775808_i64;
    pub const WIDE_MAX: i64 = 9223372036854775807_i64;
    /// Constructs a new `UnusualEnums` message from values.
    pub fn new(
        bit: UnusualEnumsBit,
        inverted: UnusualEnumsInverted,
        undescribed: UnusualEnumsUndescribed,
        negated: UnusualEnumsNegated,
        wide: UnusualEnumsWide,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 10] };
        res.set_bit(bit)?;
        res.set_inverted(inverted)?;
        res.set_undescribed(undescribed)?;
        res.set_negated(negated)?;
        res.set_wide(wide)?;
        Ok(res)
    }
    /// Returns the raw `UnusualEnums` message payload.
    pub fn raw(&self) -> &[u8; 10] {
        &self.raw
    }
    /// Returns the value of `Bit`.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn bit(&self) -> UnusualEnumsBit {
        match self.bit_raw_val() {
            v @ (0 | 1) => UnusualEnumsBit::Any(v),
            _ => UnusualEnumsBit::Other(self.bit_phys_val()),
        }
    }
    /// Returns the physical value of `Bit`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_phys_val(&self) -> bool {
        self.bit_raw_val() == 1
    }
    /// Returns the raw value of `Bit`.
    ///
    /// - Start bit: 0
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_raw_val(&self) -> u8 {
        self.raw[0] & 0x01
    }
    /// Sets the raw value of `Bit`.
    #[inline(always)]
    pub fn set_bit_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0xfe) | (value & 0x01);
    }
    /// Sets the value of `Bit`.
    #[inline(always)]
    pub fn set_bit(&mut self, value: UnusualEnumsBit) -> Result<(), CanError> {
        let value = match value {
            UnusualEnumsBit::Any(v @ (0 | 1)) => v,
            UnusualEnumsBit::Any(_) => {
                return Err(CanError::ParameterOutOfRange {
                    message_id: UnusualEnums::MESSAGE_ID,
                    signal: Some("Bit"),
                });
            }
            UnusualEnumsBit::Other(v) => return self.set_bit_phys_val(v),
        };
        self.set_bit_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `Bit`.
    #[inline(always)]
    pub fn set_bit_phys_val(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[0] = (self.raw[0] & 0xfe) | (value & 0x01);
        Ok(())
    }
    /// Returns the value of `Inverted`.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn inverted(&self) -> UnusualEnumsInverted {
        match self.inverted_raw_val() {
            v @ (0 | 1) => UnusualEnumsInverted::Any(v),
            _ => UnusualEnumsInverted::Other(self.inverted_phys_val()),
        }
    }
    /// Returns the physical value of `Inverted`, even if the raw value has a description.
    ///
    /// - Factor: -1
    /// - Offset: 1
    #[inline(always)]
    pub fn inverted_phys_val(&self) -> bool {
        self.inverted_raw_val() == 0
    }
    /// Returns the raw value of `Inverted`.
    ///
    /// - Start bit: 1
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn inverted_raw_val(&self) -> u8 {
        (self.raw[0] >> 1) & 0x01
    }
    /// Sets the raw value of `Inverted`.
    #[inline(always)]
    pub fn set_inverted_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0xfd) | ((value << 1) & 0x02);
    }
    /// Sets the value of `Inverted`.
    #[inline(always)]
    pub fn set_inverted(&mut self, value: UnusualEnumsInverted) -> Result<(), CanError> {
        let value = match value {
            UnusualEnumsInverted::Any(v @ (0 | 1)) => v,
            UnusualEnumsInverted::Any(_) => {
                return Err(CanError::ParameterOutOfRange {
                    message_id: UnusualEnums::MESSAGE_ID,
                    signal: Some("Inverted"),
                });
            }
            UnusualEnumsInverted::Other(v) => return self.set_inverted_phys_val(v),
        };
        self.set_inverted_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `Inverted`.
    #[inline(always)]
    pub fn set_inverted_phys_val(&mut self, value: bool) -> Result<(), CanError> {
        let value = !value as u8;
        self.raw[0] = (self.raw[0] & 0xfd) | ((value << 1) & 0x02);
        Ok(())
    }
    /// Returns the value of `Undescribed`.
    ///
    /// - Min: 0
    /// - Max: 3
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn undescribed(&self) -> UnusualEnumsUndescribed {
        UnusualEnumsUndescribed::Other(self.undescribed_phys_val())
    }
    /// Returns the physical value of `Undescribed`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn undescribed_phys_val(&self) -> u8 {
        self.undescribed_raw_val()
    }
    /// Returns the raw value of `Undescribed`.
    ///
    /// - Start bit: 2
    /// - Signal size: 2 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn undescribed_raw_val(&self) -> u8 {
        (self.raw[0] >> 2) & 0x03
    }
    /// Sets the raw value of `Undescribed`.
    #[inline(always)]
    pub fn set_undescribed_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0xf3) | ((value << 2) & 0x0c);
    }
    /// Sets the value of `Undescribed`.
    #[inline(always)]
    pub fn set_undescribed(
        &mut self,
        value: UnusualEnumsUndescribed,
    ) -> Result<(), CanError> {
        let UnusualEnumsUndescribed::Other(v) = value;
        self.set_undescribed_phys_val(v)
    }
    /// Sets the physical value of `Undescribed`.
    #[inline(always)]
    pub fn set_undescribed_phys_val(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=3_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: UnusualEnums::MESSAGE_ID,
                signal: Some("Undescribed"),
            });
        }
        if !(0..=3).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: UnusualEnums::MESSAGE_ID,
                signal: Some("Undescribed"),
            });
        }
        self.raw[0] = (self.raw[0] & 0xf3) | ((value << 2) & 0x0c);
        Ok(())
    }
    /// Returns the value of `Negated`.
    ///
    /// - Min: -250
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn negated(&self) -> UnusualEnumsNegated {
        match self.negated_raw_val() {
            0 => UnusualEnumsNegated::Off,
            255 => UnusualEnumsNegated::Invalid,
            _ => UnusualEnumsNegated::Other(self.negated_phys_val()),
        }
    }
    /// Returns the physical value of `Negated`, even if the raw value has a description.
    ///
    /// - Factor: -1
    /// - Offset: 0
    #[inline(always)]
    pub fn negated_phys_val(&self) -> i16 {
        let signal = self.raw[1];
        let factor = -1;
        i16::from(signal).saturating_mul(factor).saturating_add(0)
    }
    /// Returns the raw value of `Negated`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn negated_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `Negated`.
    #[inline(always)]
    pub fn set_negated_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Sets the value of `Negated`.
    #[inline(always)]
    pub fn set_negated(&mut self, value: UnusualEnumsNegated) -> Result<(), CanError> {
        let value = match value {
            UnusualEnumsNegated::Off => 0,
            UnusualEnumsNegated::Invalid => 255,
            UnusualEnumsNegated::Other(v) => return self.set_negated_phys_val(v),
        };
        self.set_negated_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `Negated`.
    #[inline(always)]
    pub fn set_negated_phys_val(&mut self, value: i16) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(-250_i16..=0_i16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: UnusualEnums::MESSAGE_ID,
                signal: Some("Negated"),
            });
        }
        let factor = -1;
        let value = value
            .checked_sub(0)
            .and_then(|v| v.checked_div(factor))
            .filter(|v| (0..=255).contains(v))
            .ok_or(CanError::ParameterOutOfRange {
                message_id: UnusualEnums::MESSAGE_ID,
                signal: Some("Negated"),
            })?;
        let value = value as u8;
        self.raw[1] = value;
        Ok(())
    }
    /// Returns the value of `Wide`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn wide(&self) -> UnusualEnumsWide {
        match self.wide_raw_val() {
            -9223372036854775808 => UnusualEnumsWide::Min,
            -1 => UnusualEnumsWide::Invalid,
            _ => UnusualEnumsWide::Other(self.wide_phys_val()),
        }
    }
    /// Returns the physical value of `Wide`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn wide_phys_val(&self) -> i64 {
        self.wide_raw_val()
    }
    /// Returns the raw value of `Wide`.
    ///
    /// - Start bit: 16
    /// - Signal size: 64 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn wide_raw_val(&self) -> i64 {
        (u64::from(self.raw[2]) | (u64::from(self.raw[3]) << 8)
            | (u64::from(self.raw[4]) << 16) | (u64::from(self.raw[5]) << 24)
            | (u64::from(self.raw[6]) << 32) | (u64::from(self.raw[7]) << 40)
            | (u64::from(self.raw[8]) << 48) | (u64::from(self.raw[9]) << 56))
            .cast_signed()
    }
    /// Sets the raw value of `Wide`.
    #[inline(always)]
    pub fn set_wide_raw_val(&mut self, value: i64) {
        let value = u64::from_ne_bytes(value.to_ne_bytes());
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        self.raw[4] = (value >> 16).to_le_bytes()[0];
        self.raw[5] = (value >> 24).to_le_bytes()[0];
        self.raw[6] = (value >> 32).to_le_bytes()[0];
        self.raw[7] = (value >> 40).to_le_bytes()[0];
        self.raw[8] = (value >> 48).to_le_bytes()[0];
        self.raw[9] = (value >> 56).to_le_bytes()[0];
    }
    /// Sets the value of `Wide`.
    #[inline(always)]
    pub fn set_wide(&mut self, value: UnusualEnumsWide) -> Result<(), CanError> {
        let value = match value {
            UnusualEnumsWide::Min => -9223372036854775808,
            UnusualEnumsWide::Invalid => -1,
            UnusualEnumsWide::Other(v) => return self.set_wide_phys_val(v),
        };
        self.set_wide_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `Wide`.
    #[inline(always)]
    pub fn set_wide_phys_val(&mut self, value: i64) -> Result<(), CanError> {
        let value = u64::from_ne_bytes(value.to_ne_bytes());
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        self.raw[4] = (value >> 16).to_le_bytes()[0];
        self.raw[5] = (value >> 24).to_le_bytes()[0];
        self.raw[6] = (value >> 32).to_le_bytes()[0];
        self.raw[7] = (value >> 40).to_le_bytes()[0];
        self.raw[8] = (value >> 48).to_le_bytes()[0];
        self.raw[9] = (value >> 56).to_le_bytes()[0];
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for UnusualEnums {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 10 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 10];
        raw.copy_from_slice(&payload[..10]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for UnusualEnums {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for UnusualEnums {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("UnusualEnums")
                .field("bit", &self.bit())
                .field("inverted", &self.inverted())
                .field("undescribed", &self.undescribed())
                .field("negated", &self.negated())
                .field("wide", &self.wide())
                .finish()
        } else {
            f.debug_tuple("UnusualEnums").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for UnusualEnums {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "UnusualEnums {{ Bit={:?} Inverted={:?} Undescribed={:?} Negated={:?} Wide={:?} }}",
            self.bit(), self.inverted(), self.undescribed(), self.negated(), self.wide(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for UnusualEnums {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        UnusualEnums::new(
                UnusualEnumsBit::Other(u.int_in_range(0..=1)? == 1),
                UnusualEnumsInverted::Other(u.int_in_range(0..=1)? == 1),
                UnusualEnumsUndescribed::Other(u.int_in_range(0..=3)?),
                UnusualEnumsNegated::Other(u.int_in_range(-250..=0)?),
                UnusualEnumsWide::Other(
                    u.int_in_range(-9223372036854775808..=9223372036854775807)?,
                ),
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for Bit
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum UnusualEnumsBit {
    /// The raw value, because several values have this description.
    Any(u8),
    /// The physical value, if the raw value has no description.
    Other(bool),
}
impl From<UnusualEnumsBit> for bool {
    fn from(val: UnusualEnumsBit) -> bool {
        match val {
            UnusualEnumsBit::Any(v) => v != 0,
            UnusualEnumsBit::Other(x) => x,
        }
    }
}
/// Defined values for Inverted
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum UnusualEnumsInverted {
    /// The raw value, because several values have this description.
    Any(u8),
    /// The physical value, if the raw value has no description.
    Other(bool),
}
impl UnusualEnumsInverted {
    /// Returns the physical value of `Inverted`.
    pub fn phys_val(self) -> bool {
        match self {
            UnusualEnumsInverted::Any(v) => v == 0,
            UnusualEnumsInverted::Other(x) => x,
        }
    }
}
/// Defined values for Undescribed
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum UnusualEnumsUndescribed {
    /// The physical value, if the raw value has no description.
    Other(u8),
}
impl From<UnusualEnumsUndescribed> for u8 {
    fn from(val: UnusualEnumsUndescribed) -> u8 {
        match val {
            UnusualEnumsUndescribed::Other(x) => x,
        }
    }
}
/// Defined values for Negated
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum UnusualEnumsNegated {
    Off,
    Invalid,
    /// The physical value, if the raw value has no description.
    Other(i16),
}
impl UnusualEnumsNegated {
    /// Returns the physical value of `Negated`.
    pub fn phys_val(self) -> i16 {
        let signal: u8 = match self {
            UnusualEnumsNegated::Off => 0,
            UnusualEnumsNegated::Invalid => 255,
            UnusualEnumsNegated::Other(x) => return x,
        };
        let factor = -1;
        i16::from(signal).saturating_mul(factor).saturating_add(0)
    }
}
/// Defined values for Wide
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum UnusualEnumsWide {
    Min,
    Invalid,
    /// The physical value, if the raw value has no description.
    Other(i64),
}
impl From<UnusualEnumsWide> for i64 {
    fn from(val: UnusualEnumsWide) -> i64 {
        match val {
            UnusualEnumsWide::Min => -9223372036854775808,
            UnusualEnumsWide::Invalid => -1,
            UnusualEnumsWide::Other(x) => x,
        }
    }
}
/// Self_
///
/// - Standard ID: 1392 (0x570)
/// - Size: 3 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct XSelf {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 3],
}
impl XSelf {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x570).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 3;
    pub const XGEN_MIN: u8 = 0_u8;
    pub const XGEN_MAX: u8 = 255_u8;
    pub const XTYPE_MIN: u8 = 0_u8;
    pub const XTYPE_MAX: u8 = 255_u8;
    pub const LEVEL_MIN: u8 = 0_u8;
    pub const LEVEL_MAX: u8 = 255_u8;
    /// Constructs a new `Self_` message from values.
    pub fn new(xgen: u8, xtype: u8, level: XSelfLevel) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 3] };
        res.set_xgen(xgen)?;
        res.set_xtype(xtype)?;
        res.set_level(level)?;
        Ok(res)
    }
    /// Returns the raw `Self_` message payload.
    pub fn raw(&self) -> &[u8; 3] {
        &self.raw
    }
    /// Returns the value of `Gen`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn xgen(&self) -> u8 {
        self.xgen_raw_val()
    }
    /// Returns the raw value of `Gen`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn xgen_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `Gen`.
    #[inline(always)]
    pub fn set_xgen_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Sets the value of `Gen`.
    #[inline(always)]
    pub fn set_xgen(&mut self, value: u8) -> Result<(), CanError> {
        self.raw[0] = value;
        Ok(())
    }
    /// Returns the value of `type_`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn xtype(&self) -> u8 {
        self.xtype_raw_val()
    }
    /// Returns the raw value of `type_`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn xtype_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `type_`.
    #[inline(always)]
    pub fn set_xtype_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Sets the value of `type_`.
    #[inline(always)]
    pub fn set_xtype(&mut self, value: u8) -> Result<(), CanError> {
        self.raw[1] = value;
        Ok(())
    }
    /// Returns the value of `Level`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn level(&self) -> XSelfLevel {
        match self.level_raw_val() {
            v @ (0 | 2) => XSelfLevel::Plus5v(v),
            1 => XSelfLevel::Minus5v,
            3 => XSelfLevel::MS,
            v @ (4 | 5) => XSelfLevel::NotUsed(v),
            6 => XSelfLevel::XOther,
            7 => XSelfLevel::X,
            8 => XSelfLevel::Mode,
            9 => XSelfLevel::Mode3,
            10 => XSelfLevel::Mode2,
            11 => XSelfLevel::Ab,
            12 => XSelfLevel::AB,
            _ => XSelfLevel::Other(self.level_phys_val()),
        }
    }
    /// Returns the physical value of `Level`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn level_phys_val(&self) -> u8 {
        self.level_raw_val()
    }
    /// Returns the raw value of `Level`.
    ///
    /// - Start bit: 16
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn level_raw_val(&self) -> u8 {
        self.raw[2]
    }
    /// Sets the raw value of `Level`.
    #[inline(always)]
    pub fn set_level_raw_val(&mut self, value: u8) {
        self.raw[2] = value;
    }
    /// Sets the value of `Level`.
    #[inline(always)]
    pub fn set_level(&mut self, value: XSelfLevel) -> Result<(), CanError> {
        let value = match value {
            XSelfLevel::Plus5v(v @ (0 | 2)) => v,
            XSelfLevel::Plus5v(_) => {
                return Err(CanError::ParameterOutOfRange {
                    message_id: XSelf::MESSAGE_ID,
                    signal: Some("Level"),
                });
            }
            XSelfLevel::Minus5v => 1,
            XSelfLevel::MS => 3,
            XSelfLevel::NotUsed(v @ (4 | 5)) => v,
            XSelfLevel::NotUsed(_) => {
                return Err(CanError::ParameterOutOfRange {
                    message_id: XSelf::MESSAGE_ID,
                    signal: Some("Level"),
                });
            }
            XSelfLevel::XOther => 6,
            XSelfLevel::X => 7,
            XSelfLevel::Mode => 8,
            XSelfLevel::Mode3 => 9,
            XSelfLevel::Mode2 => 10,
            XSelfLevel::Ab => 11,
            XSelfLevel::AB => 12,
            XSelfLevel::Other(v) => return self.set_level_phys_val(v),
        };
        self.set_level_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `Level`.
    #[inline(always)]
    pub fn set_level_phys_val(&mut self, value: u8) -> Result<(), CanError> {
        self.raw[2] = value;
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for XSelf {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 3 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 3];
        raw.copy_from_slice(&payload[..3]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for XSelf {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for XSelf {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("XSelf")
                .field("xgen", &self.xgen())
                .field("xtype", &self.xtype())
                .field("level", &self.level())
                .finish()
        } else {
            f.debug_tuple("XSelf").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for XSelf {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f, "XSelf {{ Gen={:?} type_={:?} Level={:?} }}", self.xgen(), self.xtype(),
            self.level(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for XSelf {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        XSelf::new(
                u.int_in_range(0..=255)?,
                u.int_in_range(0..=255)?,
                XSelfLevel::Other(u.int_in_range(0..=255)?),
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for Level
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum XSelfLevel {
    /// The raw value, because several values have this description.
    Plus5v(u8),
    Minus5v,
    MS,
    /// The raw value, because several values have this description.
    NotUsed(u8),
    XOther,
    X,
    Mode,
    /// Renamed from "Mode*" to avoid a name clash.
    Mode3,
    Mode2,
    Ab,
    AB,
    /// The physical value, if the raw value has no description.
    Other(u8),
}
impl From<XSelfLevel> for u8 {
    fn from(val: XSelfLevel) -> u8 {
        match val {
            XSelfLevel::Plus5v(v) => v,
            XSelfLevel::Minus5v => 1,
            XSelfLevel::MS => 3,
            XSelfLevel::NotUsed(v) => v,
            XSelfLevel::XOther => 6,
            XSelfLevel::X => 7,
            XSelfLevel::Mode => 8,
            XSelfLevel::Mode3 => 9,
            XSelfLevel::Mode2 => 10,
            XSelfLevel::Ab => 11,
            XSelfLevel::AB => 12,
            XSelfLevel::Other(x) => x,
        }
    }
}
/// WideEnum
///
/// - Standard ID: 1395 (0x573)
/// - Size: 8 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct WideEnum {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 8],
}
impl WideEnum {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x573).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const UNSIGNED_MIN: u64 = 0_u64;
    pub const UNSIGNED_MAX: u64 = 18446744073709551615_u64;
    /// Constructs a new `WideEnum` message from values.
    pub fn new(unsigned: WideEnumUnsigned) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_unsigned(unsigned)?;
        Ok(res)
    }
    /// Returns the raw `WideEnum` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `Unsigned`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn unsigned(&self) -> WideEnumUnsigned {
        match self.unsigned_raw_val() {
            0 => WideEnumUnsigned::Off,
            18446744073709551614 => WideEnumUnsigned::Error,
            18446744073709551615 => WideEnumUnsigned::Invalid,
            _ => WideEnumUnsigned::Other(self.unsigned_phys_val()),
        }
    }
    /// Returns the physical value of `Unsigned`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn unsigned_phys_val(&self) -> u64 {
        self.unsigned_raw_val()
    }
    /// Returns the raw value of `Unsigned`.
    ///
    /// - Start bit: 0
    /// - Signal size: 64 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn unsigned_raw_val(&self) -> u64 {
        u64::from(self.raw[0]) | (u64::from(self.raw[1]) << 8)
            | (u64::from(self.raw[2]) << 16) | (u64::from(self.raw[3]) << 24)
            | (u64::from(self.raw[4]) << 32) | (u64::from(self.raw[5]) << 40)
            | (u64::from(self.raw[6]) << 48) | (u64::from(self.raw[7]) << 56)
    }
    /// Sets the raw value of `Unsigned`.
    #[inline(always)]
    pub fn set_unsigned_raw_val(&mut self, value: u64) {
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
        self.raw[2] = (value >> 16).to_le_bytes()[0];
        self.raw[3] = (value >> 24).to_le_bytes()[0];
        self.raw[4] = (value >> 32).to_le_bytes()[0];
        self.raw[5] = (value >> 40).to_le_bytes()[0];
        self.raw[6] = (value >> 48).to_le_bytes()[0];
        self.raw[7] = (value >> 56).to_le_bytes()[0];
    }
    /// Sets the value of `Unsigned`.
    #[inline(always)]
    pub fn set_unsigned(&mut self, value: WideEnumUnsigned) -> Result<(), CanError> {
        let value = match value {
            WideEnumUnsigned::Off => 0,
            WideEnumUnsigned::Error => 18446744073709551614,
            WideEnumUnsigned::Invalid => 18446744073709551615,
            WideEnumUnsigned::Other(v) => return self.set_unsigned_phys_val(v),
        };
        self.set_unsigned_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `Unsigned`.
    #[inline(always)]
    pub fn set_unsigned_phys_val(&mut self, value: u64) -> Result<(), CanError> {
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
        self.raw[2] = (value >> 16).to_le_bytes()[0];
        self.raw[3] = (value >> 24).to_le_bytes()[0];
        self.raw[4] = (value >> 32).to_le_bytes()[0];
        self.raw[5] = (value >> 40).to_le_bytes()[0];
        self.raw[6] = (value >> 48).to_le_bytes()[0];
        self.raw[7] = (value >> 56).to_le_bytes()[0];
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for WideEnum {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for WideEnum {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for WideEnum {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("WideEnum").field("unsigned", &self.unsigned()).finish()
        } else {
            f.debug_tuple("WideEnum").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for WideEnum {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "WideEnum {{ Unsigned={:?} }}", self.unsigned(),);
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for WideEnum {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        WideEnum::new(WideEnumUnsigned::Other(u.int_in_range(0..=18446744073709551615)?))
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for Unsigned
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum WideEnumUnsigned {
    Off,
    Error,
    Invalid,
    /// The physical value, if the raw value has no description.
    Other(u64),
}
impl From<WideEnumUnsigned> for u64 {
    fn from(val: WideEnumUnsigned) -> u64 {
        match val {
            WideEnumUnsigned::Off => 0,
            WideEnumUnsigned::Error => 18446744073709551614,
            WideEnumUnsigned::Invalid => 18446744073709551615,
            WideEnumUnsigned::Other(x) => x,
        }
    }
}
/// MultiplexedEnum
///
/// - Standard ID: 1365 (0x555)
/// - Size: 2 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct MultiplexedEnum {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 2],
}
impl MultiplexedEnum {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x555).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 2;
    pub const MUX_MIN: u8 = 0_u8;
    pub const MUX_MAX: u8 = 255_u8;
    pub const LEVEL_MIN: f32 = 0_f32;
    pub const LEVEL_MAX: f32 = 100_f32;
    /// Constructs a new `MultiplexedEnum` message from values.
    pub fn new(mux: u8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 2] };
        res.set_mux(mux)?;
        Ok(res)
    }
    /// Returns the raw `MultiplexedEnum` message payload.
    pub fn raw(&self) -> &[u8; 2] {
        &self.raw
    }
    /// Returns the raw value of `Mux`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn mux_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `Mux`.
    #[allow(dead_code)]
    #[inline(always)]
    fn set_mux_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Selects the active multiplexed sub-message for `Mux`.
    pub fn mux_multiplexed(&self) -> Result<MultiplexedEnumMuxIndex, CanError> {
        match self.mux_raw_val() {
            1 => {
                Ok(
                    MultiplexedEnumMuxIndex::M1(MultiplexedEnumMuxM1 {
                        raw: self.raw,
                    }),
                )
            }
            index => {
                Err(CanError::InvalidMultiplexor {
                    message_id: MultiplexedEnum::MESSAGE_ID,
                    multiplexor: index.into(),
                })
            }
        }
    }
    /// Sets the value of `Mux`.
    #[inline(always)]
    fn set_mux(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexedEnum::MESSAGE_ID,
                signal: Some("Mux"),
            });
        }
        self.raw[0] = value;
        Ok(())
    }
    /// Sets the raw value of `Mux` to 1, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m1(&mut self, value: MultiplexedEnumMuxM1) -> Result<(), CanError> {
        self.raw[1] = value.raw[1];
        self.set_mux_raw_val(1);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for MultiplexedEnum {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 2 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 2];
        raw.copy_from_slice(&payload[..2]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for MultiplexedEnum {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for MultiplexedEnum {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("MultiplexedEnum").finish()
        } else {
            f.debug_tuple("MultiplexedEnum").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MultiplexedEnum {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "MultiplexedEnum {{ }}",);
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for MultiplexedEnum {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        MultiplexedEnum::new(u.int_in_range(0..=255)?)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for Level
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum MultiplexedEnumLevel {
    On,
    Invalid,
    /// The physical value, if the raw value has no description.
    Other(f32),
}
impl MultiplexedEnumLevel {
    /// Returns the physical value of `Level`.
    pub fn phys_val(self) -> f32 {
        let signal: u8 = match self {
            MultiplexedEnumLevel::On => 2,
            MultiplexedEnumLevel::Invalid => 255,
            MultiplexedEnumLevel::Other(x) => return x,
        };
        let factor = 0.5_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
}
/// Defined values for multiplexed signal MultiplexedEnum
#[derive(Clone, Copy)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum MultiplexedEnumMuxIndex {
    M1(MultiplexedEnumMuxM1),
}
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Copy)]
pub struct MultiplexedEnumMuxM1 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 2],
}
impl Default for MultiplexedEnumMuxM1 {
    fn default() -> Self {
        Self::new()
    }
}
impl MultiplexedEnumMuxM1 {
    pub fn new() -> Self {
        Self { raw: [0x00; 2] }
    }
    /// Returns the value of `Level`.
    ///
    /// - Min: 0
    /// - Max: 100
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn level(&self) -> MultiplexedEnumLevel {
        match self.level_raw_val() {
            2 => MultiplexedEnumLevel::On,
            255 => MultiplexedEnumLevel::Invalid,
            _ => MultiplexedEnumLevel::Other(self.level_phys_val()),
        }
    }
    /// Returns the physical value of `Level`, even if the raw value has a description.
    ///
    /// - Factor: 0.5
    /// - Offset: 0
    #[inline(always)]
    pub fn level_phys_val(&self) -> f32 {
        let signal = self.raw[1];
        let factor = 0.5_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `Level`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn level_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `Level`.
    #[inline(always)]
    pub fn set_level_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Sets the value of `Level`.
    #[inline(always)]
    pub fn set_level(&mut self, value: MultiplexedEnumLevel) -> Result<(), CanError> {
        let value = match value {
            MultiplexedEnumLevel::On => 2,
            MultiplexedEnumLevel::Invalid => 255,
            MultiplexedEnumLevel::Other(v) => return self.set_level_phys_val(v),
        };
        self.set_level_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `Level`.
    #[inline(always)]
    pub fn set_level_phys_val(&mut self, value: f32) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_f32..=100_f32).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexedEnum::MESSAGE_ID,
                signal: Some("Level"),
            });
        }
        let factor = 0.5_f32;
        let offset = 0_f32;
        let value = (value - offset) / factor;
        if !(value > -0.5_f32 && value < 255.5_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MultiplexedEnum::MESSAGE_ID,
                signal: Some("Level"),
            });
        }
        let value = (value + 0.49999997_f32) as u8;
        self.raw[1] = value;
        Ok(())
    }
}
/// LargerIntsWithOffsets
///
/// - Standard ID: 1338 (0x53a)
/// - Size: 8 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct LargerIntsWithOffsets {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 8],
}
impl LargerIntsWithOffsets {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x53a).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const TWELVE_MIN: i16 = -1000_i16;
    pub const TWELVE_MAX: i16 = 3000_i16;
    pub const SIXTEEN_MIN: i32 = -1000_i32;
    pub const SIXTEEN_MAX: i32 = 64535_i32;
    /// Constructs a new `LargerIntsWithOffsets` message from values.
    pub fn new(twelve: i16, sixteen: i32) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_twelve(twelve)?;
        res.set_sixteen(sixteen)?;
        Ok(res)
    }
    /// Returns the raw `LargerIntsWithOffsets` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `Twelve`.
    ///
    /// - Min: -1000
    /// - Max: 3000
    /// - Unit: Not specified
    /// - Receivers: XXX
    /// - Factor: 1
    /// - Offset: -1000
    #[inline(always)]
    pub fn twelve(&self) -> i16 {
        let signal = u16::from(self.raw[0]) | (u16::from(self.raw[1] & 0x0f) << 8);
        let factor = 1;
        signal.cast_signed().saturating_mul(factor).saturating_sub(1000)
    }
    /// Returns the raw value of `Twelve`.
    ///
    /// - Start bit: 0
    /// - Signal size: 12 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn twelve_raw_val(&self) -> u16 {
        u16::from(self.raw[0]) | (u16::from(self.raw[1] & 0x0f) << 8)
    }
    /// Sets the raw value of `Twelve`.
    #[inline(always)]
    pub fn set_twelve_raw_val(&mut self, value: u16) {
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (self.raw[1] & 0xf0) | ((value >> 8).to_le_bytes()[0] & 0x0f);
    }
    /// Sets the value of `Twelve`.
    #[inline(always)]
    pub fn set_twelve(&mut self, value: i16) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(-1000_i16..=3000_i16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: LargerIntsWithOffsets::MESSAGE_ID,
                signal: Some("Twelve"),
            });
        }
        let factor = 1;
        let value = value
            .checked_add(1000)
            .and_then(|v| v.checked_div(factor))
            .filter(|v| (0..=4095).contains(v))
            .ok_or(CanError::ParameterOutOfRange {
                message_id: LargerIntsWithOffsets::MESSAGE_ID,
                signal: Some("Twelve"),
            })?;
        let value = value as u16;
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (self.raw[1] & 0xf0) | ((value >> 8).to_le_bytes()[0] & 0x0f);
        Ok(())
    }
    /// Returns the value of `Sixteen`.
    ///
    /// - Min: -1000
    /// - Max: 64535
    /// - Unit: Not specified
    /// - Receivers: XXX
    /// - Factor: 1
    /// - Offset: -1000
    #[inline(always)]
    pub fn sixteen(&self) -> i32 {
        let signal = u16::from(self.raw[1] >> 4) | (u16::from(self.raw[2]) << 4)
            | (u16::from(self.raw[3] & 0x0f) << 12);
        let factor = 1;
        i32::from(signal).saturating_mul(factor).saturating_sub(1000)
    }
    /// Returns the raw value of `Sixteen`.
    ///
    /// - Start bit: 12
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sixteen_raw_val(&self) -> u16 {
        u16::from(self.raw[1] >> 4) | (u16::from(self.raw[2]) << 4)
            | (u16::from(self.raw[3] & 0x0f) << 12)
    }
    /// Sets the raw value of `Sixteen`.
    #[inline(always)]
    pub fn set_sixteen_raw_val(&mut self, value: u16) {
        self.raw[1] = (self.raw[1] & 0x0f) | ((value.to_le_bytes()[0] << 4) & 0xf0);
        self.raw[2] = (value >> 4).to_le_bytes()[0];
        self.raw[3] = (self.raw[3] & 0xf0) | ((value >> 12).to_le_bytes()[0] & 0x0f);
    }
    /// Sets the value of `Sixteen`.
    #[inline(always)]
    pub fn set_sixteen(&mut self, value: i32) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(-1000_i32..=64535_i32).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: LargerIntsWithOffsets::MESSAGE_ID,
                signal: Some("Sixteen"),
            });
        }
        let factor = 1;
        let value = value
            .checked_add(1000)
            .and_then(|v| v.checked_div(factor))
            .filter(|v| (0..=65535).contains(v))
            .ok_or(CanError::ParameterOutOfRange {
                message_id: LargerIntsWithOffsets::MESSAGE_ID,
                signal: Some("Sixteen"),
            })?;
        let value = value as u16;
        self.raw[1] = (self.raw[1] & 0x0f) | ((value.to_le_bytes()[0] << 4) & 0xf0);
        self.raw[2] = (value >> 4).to_le_bytes()[0];
        self.raw[3] = (self.raw[3] & 0xf0) | ((value >> 12).to_le_bytes()[0] & 0x0f);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for LargerIntsWithOffsets {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for LargerIntsWithOffsets {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for LargerIntsWithOffsets {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("LargerIntsWithOffsets")
                .field("twelve", &self.twelve())
                .field("sixteen", &self.sixteen())
                .finish()
        } else {
            f.debug_tuple("LargerIntsWithOffsets").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for LargerIntsWithOffsets {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f, "LargerIntsWithOffsets {{ Twelve={:?} Sixteen={:?} }}", self.twelve(),
            self.sixteen(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for LargerIntsWithOffsets {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        LargerIntsWithOffsets::new(
                u.int_in_range(-1000..=3000)?,
                u.int_in_range(-1000..=64535)?,
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// NameClash
///
/// - Standard ID: 1378 (0x562)
/// - Size: 7 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct NameClash {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 7],
}
impl NameClash {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x562).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 7;
    pub const VALUE_MIN: u8 = 0_u8;
    pub const VALUE_MAX: u8 = 255_u8;
    pub const VALUE_2_MIN: u8 = 0_u8;
    pub const VALUE_2_MAX: u8 = 255_u8;
    pub const VALUE_RAW_VAL_2_MIN: u8 = 0_u8;
    pub const VALUE_RAW_VAL_2_MAX: u8 = 255_u8;
    pub const RAW_2_MIN: u8 = 0_u8;
    pub const RAW_2_MAX: u8 = 255_u8;
    pub const NEW_2_MIN: u8 = 0_u8;
    pub const NEW_2_MAX: u8 = 255_u8;
    pub const STATE_2_MIN: u8 = 0_u8;
    pub const STATE_2_MAX: u8 = 255_u8;
    pub const TRY_FROM_2_MIN: u8 = 0_u8;
    pub const TRY_FROM_2_MAX: u8 = 255_u8;
    /// Constructs a new `NameClash` message from values.
    pub fn new(
        value: u8,
        value_2: u8,
        value_raw_val_2: u8,
        raw_2: u8,
        new_2: u8,
        state_2: NameClashState2,
        try_from_2: u8,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 7] };
        res.set_value(value)?;
        res.set_value_2(value_2)?;
        res.set_value_raw_val_2(value_raw_val_2)?;
        res.set_raw_2(raw_2)?;
        res.set_new_2(new_2)?;
        res.set_state_2(state_2)?;
        res.set_try_from_2(try_from_2)?;
        Ok(res)
    }
    /// Returns the raw `NameClash` message payload.
    pub fn raw(&self) -> &[u8; 7] {
        &self.raw
    }
    /// Returns the value of `Value`.
    ///
    /// Comment of Value
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn value(&self) -> u8 {
        self.value_raw_val()
    }
    /// Returns the raw value of `Value`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn value_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `Value`.
    #[inline(always)]
    pub fn set_value_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Sets the value of `Value`.
    #[inline(always)]
    pub fn set_value(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: NameClash::MESSAGE_ID,
                signal: Some("Value"),
            });
        }
        self.raw[0] = value;
        Ok(())
    }
    /// Returns the value of `VALUE_2`.
    ///
    /// Renamed from `VALUE` to avoid a name clash.
    ///
    /// Comment of VALUE
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn value_2(&self) -> u8 {
        self.value_2_raw_val()
    }
    /// Returns the raw value of `VALUE_2`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn value_2_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `VALUE_2`.
    #[inline(always)]
    pub fn set_value_2_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Sets the value of `VALUE_2`.
    #[inline(always)]
    pub fn set_value_2(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: NameClash::MESSAGE_ID,
                signal: Some("VALUE_2"),
            });
        }
        self.raw[1] = value;
        Ok(())
    }
    /// Returns the value of `value_raw_val_2`.
    ///
    /// Renamed from `value_raw_val` to avoid a name clash.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn value_raw_val_2(&self) -> u8 {
        self.value_raw_val_2_raw_val()
    }
    /// Returns the raw value of `value_raw_val_2`.
    ///
    /// - Start bit: 16
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn value_raw_val_2_raw_val(&self) -> u8 {
        self.raw[2]
    }
    /// Sets the raw value of `value_raw_val_2`.
    #[inline(always)]
    pub fn set_value_raw_val_2_raw_val(&mut self, value: u8) {
        self.raw[2] = value;
    }
    /// Sets the value of `value_raw_val_2`.
    #[inline(always)]
    pub fn set_value_raw_val_2(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: NameClash::MESSAGE_ID,
                signal: Some("value_raw_val_2"),
            });
        }
        self.raw[2] = value;
        Ok(())
    }
    /// Returns the value of `Raw_2`.
    ///
    /// Renamed from `Raw` to avoid a name clash.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn raw_2(&self) -> u8 {
        self.raw_2_raw_val()
    }
    /// Returns the raw value of `Raw_2`.
    ///
    /// - Start bit: 24
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn raw_2_raw_val(&self) -> u8 {
        self.raw[3]
    }
    /// Sets the raw value of `Raw_2`.
    #[inline(always)]
    pub fn set_raw_2_raw_val(&mut self, value: u8) {
        self.raw[3] = value;
    }
    /// Sets the value of `Raw_2`.
    #[inline(always)]
    pub fn set_raw_2(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: NameClash::MESSAGE_ID,
                signal: Some("Raw_2"),
            });
        }
        self.raw[3] = value;
        Ok(())
    }
    /// Returns the value of `New_2`.
    ///
    /// Renamed from `New` to avoid a name clash.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn new_2(&self) -> u8 {
        self.new_2_raw_val()
    }
    /// Returns the raw value of `New_2`.
    ///
    /// - Start bit: 32
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn new_2_raw_val(&self) -> u8 {
        self.raw[4]
    }
    /// Sets the raw value of `New_2`.
    #[inline(always)]
    pub fn set_new_2_raw_val(&mut self, value: u8) {
        self.raw[4] = value;
    }
    /// Sets the value of `New_2`.
    #[inline(always)]
    pub fn set_new_2(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: NameClash::MESSAGE_ID,
                signal: Some("New_2"),
            });
        }
        self.raw[4] = value;
        Ok(())
    }
    /// Returns the value of `State_2`.
    ///
    /// Renamed from `State` to avoid a name clash.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn state_2(&self) -> NameClashState2 {
        match self.state_2_raw_val() {
            0 => NameClashState2::Off,
            1 => NameClashState2::On,
            _ => NameClashState2::Other(self.state_2_phys_val()),
        }
    }
    /// Returns the physical value of `State_2`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn state_2_phys_val(&self) -> u8 {
        self.state_2_raw_val()
    }
    /// Returns the raw value of `State_2`.
    ///
    /// - Start bit: 40
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn state_2_raw_val(&self) -> u8 {
        self.raw[5]
    }
    /// Sets the raw value of `State_2`.
    #[inline(always)]
    pub fn set_state_2_raw_val(&mut self, value: u8) {
        self.raw[5] = value;
    }
    /// Sets the value of `State_2`.
    #[inline(always)]
    pub fn set_state_2(&mut self, value: NameClashState2) -> Result<(), CanError> {
        let value = match value {
            NameClashState2::Off => 0,
            NameClashState2::On => 1,
            NameClashState2::Other(v) => return self.set_state_2_phys_val(v),
        };
        self.set_state_2_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `State_2`.
    #[inline(always)]
    pub fn set_state_2_phys_val(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: NameClash::MESSAGE_ID,
                signal: Some("State_2"),
            });
        }
        self.raw[5] = value;
        Ok(())
    }
    /// Returns the value of `try_from_2`.
    ///
    /// Renamed from `try_from` to avoid a name clash.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn try_from_2(&self) -> u8 {
        self.try_from_2_raw_val()
    }
    /// Returns the raw value of `try_from_2`.
    ///
    /// - Start bit: 48
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn try_from_2_raw_val(&self) -> u8 {
        self.raw[6]
    }
    /// Sets the raw value of `try_from_2`.
    #[inline(always)]
    pub fn set_try_from_2_raw_val(&mut self, value: u8) {
        self.raw[6] = value;
    }
    /// Sets the value of `try_from_2`.
    #[inline(always)]
    pub fn set_try_from_2(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: NameClash::MESSAGE_ID,
                signal: Some("try_from_2"),
            });
        }
        self.raw[6] = value;
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for NameClash {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 7 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 7];
        raw.copy_from_slice(&payload[..7]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for NameClash {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for NameClash {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("NameClash")
                .field("value", &self.value())
                .field("value_2", &self.value_2())
                .field("value_raw_val_2", &self.value_raw_val_2())
                .field("raw_2", &self.raw_2())
                .field("new_2", &self.new_2())
                .field("state_2", &self.state_2())
                .field("try_from_2", &self.try_from_2())
                .finish()
        } else {
            f.debug_tuple("NameClash").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for NameClash {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "NameClash {{ Value={:?} VALUE_2={:?} value_raw_val_2={:?} Raw_2={:?} New_2={:?} State_2={:?} try_from_2={:?} }}",
            self.value(), self.value_2(), self.value_raw_val_2(), self.raw_2(), self
            .new_2(), self.state_2(), self.try_from_2(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for NameClash {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        NameClash::new(
                u.int_in_range(0..=255)?,
                u.int_in_range(0..=255)?,
                u.int_in_range(0..=255)?,
                u.int_in_range(0..=255)?,
                u.int_in_range(0..=255)?,
                NameClashState2::Other(u.int_in_range(0..=255)?),
                u.int_in_range(0..=255)?,
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for State_2
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum NameClashState2 {
    Off,
    On,
    /// The physical value, if the raw value has no description.
    Other(u8),
}
impl From<NameClashState2> for u8 {
    fn from(val: NameClashState2) -> u8 {
        match val {
            NameClashState2::Off => 0,
            NameClashState2::On => 1,
            NameClashState2::Other(x) => x,
        }
    }
}
/// NAME_CLASH_2
///
/// - Standard ID: 1379 (0x563)
/// - Size: 1 bytes
/// - Transmitter: Sit
///
/// Renamed from `NAME_CLASH` to avoid a name clash.
///
/// Comment of NAME_CLASH
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct NameClash2 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 1],
}
impl NameClash2 {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x563).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 1;
    pub const VALUE_MIN: u8 = 0_u8;
    pub const VALUE_MAX: u8 = 255_u8;
    /// Constructs a new `NAME_CLASH_2` message from values.
    pub fn new(value: u8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 1] };
        res.set_value(value)?;
        Ok(res)
    }
    /// Returns the raw `NAME_CLASH_2` message payload.
    pub fn raw(&self) -> &[u8; 1] {
        &self.raw
    }
    /// Returns the value of `Value`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn value(&self) -> u8 {
        self.value_raw_val()
    }
    /// Returns the raw value of `Value`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn value_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `Value`.
    #[inline(always)]
    pub fn set_value_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Sets the value of `Value`.
    #[inline(always)]
    pub fn set_value(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: NameClash2::MESSAGE_ID,
                signal: Some("Value"),
            });
        }
        self.raw[0] = value;
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for NameClash2 {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 1 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 1];
        raw.copy_from_slice(&payload[..1]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for NameClash2 {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for NameClash2 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("NameClash2").field("value", &self.value()).finish()
        } else {
            f.debug_tuple("NameClash2").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for NameClash2 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "NameClash2 {{ Value={:?} }}", self.value(),);
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for NameClash2 {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        NameClash2::new(u.int_in_range(0..=255)?)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// NameClashState
///
/// - Standard ID: 1366 (0x556)
/// - Size: 1 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct NameClashState {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 1],
}
impl NameClashState {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x556).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 1;
    pub const VALUE_MIN: u8 = 0_u8;
    pub const VALUE_MAX: u8 = 255_u8;
    /// Constructs a new `NameClashState` message from values.
    pub fn new(value: u8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 1] };
        res.set_value(value)?;
        Ok(res)
    }
    /// Returns the raw `NameClashState` message payload.
    pub fn raw(&self) -> &[u8; 1] {
        &self.raw
    }
    /// Returns the value of `Value`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn value(&self) -> u8 {
        self.value_raw_val()
    }
    /// Returns the raw value of `Value`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn value_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `Value`.
    #[inline(always)]
    pub fn set_value_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Sets the value of `Value`.
    #[inline(always)]
    pub fn set_value(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: NameClashState::MESSAGE_ID,
                signal: Some("Value"),
            });
        }
        self.raw[0] = value;
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for NameClashState {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 1 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 1];
        raw.copy_from_slice(&payload[..1]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for NameClashState {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for NameClashState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("NameClashState").field("value", &self.value()).finish()
        } else {
            f.debug_tuple("NameClashState").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for NameClashState {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "NameClashState {{ Value={:?} }}", self.value(),);
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for NameClashState {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        NameClashState::new(u.int_in_range(0..=255)?)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Result_2
///
/// - Standard ID: 1367 (0x557)
/// - Size: 1 bytes
/// - Transmitter: Sit
///
/// Renamed from `Result` to avoid a name clash.
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct Result2 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 1],
}
impl Result2 {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x557).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 1;
    pub const VALUE_MIN: u8 = 0_u8;
    pub const VALUE_MAX: u8 = 255_u8;
    /// Constructs a new `Result_2` message from values.
    pub fn new(value: u8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 1] };
        res.set_value(value)?;
        Ok(res)
    }
    /// Returns the raw `Result_2` message payload.
    pub fn raw(&self) -> &[u8; 1] {
        &self.raw
    }
    /// Returns the value of `Value`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn value(&self) -> u8 {
        self.value_raw_val()
    }
    /// Returns the raw value of `Value`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn value_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `Value`.
    #[inline(always)]
    pub fn set_value_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Sets the value of `Value`.
    #[inline(always)]
    pub fn set_value(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Result2::MESSAGE_ID,
                signal: Some("Value"),
            });
        }
        self.raw[0] = value;
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for Result2 {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 1 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 1];
        raw.copy_from_slice(&payload[..1]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for Result2 {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for Result2 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("Result2").field("value", &self.value()).finish()
        } else {
            f.debug_tuple("Result2").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Result2 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Result2 {{ Value={:?} }}", self.value(),);
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for Result2 {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        Result2::new(u.int_in_range(0..=255)?)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Option_2
///
/// - Standard ID: 1368 (0x558)
/// - Size: 1 bytes
/// - Transmitter: Sit
///
/// Renamed from `Option` to avoid a name clash.
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct Option2 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 1],
}
impl Option2 {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x558).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 1;
    pub const VALUE_MIN: u8 = 0_u8;
    pub const VALUE_MAX: u8 = 255_u8;
    /// Constructs a new `Option_2` message from values.
    pub fn new(value: u8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 1] };
        res.set_value(value)?;
        Ok(res)
    }
    /// Returns the raw `Option_2` message payload.
    pub fn raw(&self) -> &[u8; 1] {
        &self.raw
    }
    /// Returns the value of `Value`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn value(&self) -> u8 {
        self.value_raw_val()
    }
    /// Returns the raw value of `Value`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn value_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `Value`.
    #[inline(always)]
    pub fn set_value_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Sets the value of `Value`.
    #[inline(always)]
    pub fn set_value(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Option2::MESSAGE_ID,
                signal: Some("Value"),
            });
        }
        self.raw[0] = value;
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for Option2 {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 1 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 1];
        raw.copy_from_slice(&payload[..1]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for Option2 {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for Option2 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("Option2").field("value", &self.value()).finish()
        } else {
            f.debug_tuple("Option2").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Option2 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Option2 {{ Value={:?} }}", self.value(),);
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for Option2 {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        Option2::new(u.int_in_range(0..=255)?)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// NumberClash
///
/// - Standard ID: 1369 (0x559)
/// - Size: 3 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct NumberClash {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 3],
}
impl NumberClash {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x559).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 3;
    pub const VALUE_MIN: u8 = 0_u8;
    pub const VALUE_MAX: u8 = 255_u8;
    pub const VALUE_3_MIN: u8 = 0_u8;
    pub const VALUE_3_MAX: u8 = 255_u8;
    pub const VALUE_2_MIN: u8 = 0_u8;
    pub const VALUE_2_MAX: u8 = 255_u8;
    /// Constructs a new `NumberClash` message from values.
    pub fn new(
        value: u8,
        value_3: NumberClashValue3,
        value_2: NumberClashValue2,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 3] };
        res.set_value(value)?;
        res.set_value_3(value_3)?;
        res.set_value_2(value_2)?;
        Ok(res)
    }
    /// Returns the raw `NumberClash` message payload.
    pub fn raw(&self) -> &[u8; 3] {
        &self.raw
    }
    /// Returns the value of `Value`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn value(&self) -> u8 {
        self.value_raw_val()
    }
    /// Returns the raw value of `Value`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn value_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `Value`.
    #[inline(always)]
    pub fn set_value_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Sets the value of `Value`.
    #[inline(always)]
    pub fn set_value(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: NumberClash::MESSAGE_ID,
                signal: Some("Value"),
            });
        }
        self.raw[0] = value;
        Ok(())
    }
    /// Returns the value of `VALUE_3`.
    ///
    /// Renamed from `VALUE` to avoid a name clash.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn value_3(&self) -> NumberClashValue3 {
        match self.value_3_raw_val() {
            1 => NumberClashValue3::OfUpper,
            _ => NumberClashValue3::Other(self.value_3_phys_val()),
        }
    }
    /// Returns the physical value of `VALUE_3`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn value_3_phys_val(&self) -> u8 {
        self.value_3_raw_val()
    }
    /// Returns the raw value of `VALUE_3`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn value_3_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `VALUE_3`.
    #[inline(always)]
    pub fn set_value_3_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Sets the value of `VALUE_3`.
    #[inline(always)]
    pub fn set_value_3(&mut self, value: NumberClashValue3) -> Result<(), CanError> {
        let value = match value {
            NumberClashValue3::OfUpper => 1,
            NumberClashValue3::Other(v) => return self.set_value_3_phys_val(v),
        };
        self.set_value_3_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `VALUE_3`.
    #[inline(always)]
    pub fn set_value_3_phys_val(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: NumberClash::MESSAGE_ID,
                signal: Some("VALUE_3"),
            });
        }
        self.raw[1] = value;
        Ok(())
    }
    /// Returns the value of `VALUE_2`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn value_2(&self) -> NumberClashValue2 {
        match self.value_2_raw_val() {
            2 => NumberClashValue2::OfNumbered,
            _ => NumberClashValue2::Other(self.value_2_phys_val()),
        }
    }
    /// Returns the physical value of `VALUE_2`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn value_2_phys_val(&self) -> u8 {
        self.value_2_raw_val()
    }
    /// Returns the raw value of `VALUE_2`.
    ///
    /// - Start bit: 16
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn value_2_raw_val(&self) -> u8 {
        self.raw[2]
    }
    /// Sets the raw value of `VALUE_2`.
    #[inline(always)]
    pub fn set_value_2_raw_val(&mut self, value: u8) {
        self.raw[2] = value;
    }
    /// Sets the value of `VALUE_2`.
    #[inline(always)]
    pub fn set_value_2(&mut self, value: NumberClashValue2) -> Result<(), CanError> {
        let value = match value {
            NumberClashValue2::OfNumbered => 2,
            NumberClashValue2::Other(v) => return self.set_value_2_phys_val(v),
        };
        self.set_value_2_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `VALUE_2`.
    #[inline(always)]
    pub fn set_value_2_phys_val(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: NumberClash::MESSAGE_ID,
                signal: Some("VALUE_2"),
            });
        }
        self.raw[2] = value;
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for NumberClash {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 3 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 3];
        raw.copy_from_slice(&payload[..3]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for NumberClash {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for NumberClash {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("NumberClash")
                .field("value", &self.value())
                .field("value_3", &self.value_3())
                .field("value_2", &self.value_2())
                .finish()
        } else {
            f.debug_tuple("NumberClash").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for NumberClash {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f, "NumberClash {{ Value={:?} VALUE_3={:?} VALUE_2={:?} }}", self.value(),
            self.value_3(), self.value_2(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for NumberClash {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        NumberClash::new(
                u.int_in_range(0..=255)?,
                NumberClashValue3::Other(u.int_in_range(0..=255)?),
                NumberClashValue2::Other(u.int_in_range(0..=255)?),
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for VALUE_3
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum NumberClashValue3 {
    OfUpper,
    /// The physical value, if the raw value has no description.
    Other(u8),
}
impl From<NumberClashValue3> for u8 {
    fn from(val: NumberClashValue3) -> u8 {
        match val {
            NumberClashValue3::OfUpper => 1,
            NumberClashValue3::Other(x) => x,
        }
    }
}
/// Defined values for VALUE_2
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum NumberClashValue2 {
    OfNumbered,
    /// The physical value, if the raw value has no description.
    Other(u8),
}
impl From<NumberClashValue2> for u8 {
    fn from(val: NumberClashValue2) -> u8 {
        match val {
            NumberClashValue2::OfNumbered => 2,
            NumberClashValue2::Other(x) => x,
        }
    }
}
/// Number_Clash_3
///
/// - Standard ID: 1370 (0x55a)
/// - Size: 1 bytes
/// - Transmitter: Sit
///
/// Renamed from `Number_Clash` to avoid a name clash.
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct NumberClash3 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 1],
}
impl NumberClash3 {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x55a).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 1;
    pub const VALUE_MIN: u8 = 0_u8;
    pub const VALUE_MAX: u8 = 255_u8;
    /// Constructs a new `Number_Clash_3` message from values.
    pub fn new(value: u8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 1] };
        res.set_value(value)?;
        Ok(res)
    }
    /// Returns the raw `Number_Clash_3` message payload.
    pub fn raw(&self) -> &[u8; 1] {
        &self.raw
    }
    /// Returns the value of `Value`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn value(&self) -> u8 {
        self.value_raw_val()
    }
    /// Returns the raw value of `Value`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn value_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `Value`.
    #[inline(always)]
    pub fn set_value_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Sets the value of `Value`.
    #[inline(always)]
    pub fn set_value(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: NumberClash3::MESSAGE_ID,
                signal: Some("Value"),
            });
        }
        self.raw[0] = value;
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for NumberClash3 {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 1 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 1];
        raw.copy_from_slice(&payload[..1]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for NumberClash3 {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for NumberClash3 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("NumberClash3").field("value", &self.value()).finish()
        } else {
            f.debug_tuple("NumberClash3").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for NumberClash3 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "NumberClash3 {{ Value={:?} }}", self.value(),);
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for NumberClash3 {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        NumberClash3::new(u.int_in_range(0..=255)?)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// NumberClash2
///
/// - Standard ID: 1371 (0x55b)
/// - Size: 1 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct NumberClash2 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 1],
}
impl NumberClash2 {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x55b).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 1;
    pub const VALUE_MIN: u8 = 0_u8;
    pub const VALUE_MAX: u8 = 255_u8;
    /// Constructs a new `NumberClash2` message from values.
    pub fn new(value: u8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 1] };
        res.set_value(value)?;
        Ok(res)
    }
    /// Returns the raw `NumberClash2` message payload.
    pub fn raw(&self) -> &[u8; 1] {
        &self.raw
    }
    /// Returns the value of `Value`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn value(&self) -> u8 {
        self.value_raw_val()
    }
    /// Returns the raw value of `Value`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn value_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `Value`.
    #[inline(always)]
    pub fn set_value_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Sets the value of `Value`.
    #[inline(always)]
    pub fn set_value(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: NumberClash2::MESSAGE_ID,
                signal: Some("Value"),
            });
        }
        self.raw[0] = value;
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for NumberClash2 {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 1 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 1];
        raw.copy_from_slice(&payload[..1]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for NumberClash2 {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for NumberClash2 {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("NumberClash2").field("value", &self.value()).finish()
        } else {
            f.debug_tuple("NumberClash2").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for NumberClash2 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "NumberClash2 {{ Value={:?} }}", self.value(),);
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for NumberClash2 {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        NumberClash2::new(u.int_in_range(0..=255)?)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// PhysValClash
///
/// - Standard ID: 1375 (0x55f)
/// - Size: 1 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct PhysValClash {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 1],
}
impl PhysValClash {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x55f).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 1;
    /// Constructs a new `PhysValClash` message from values.
    pub fn new(
        value_phys_val: bool,
        value_phys_val_2: bool,
        state: PhysValClashState,
        set_state_phys_val_2: bool,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 1] };
        res.set_value_phys_val(value_phys_val)?;
        res.set_value_phys_val_2(value_phys_val_2)?;
        res.set_state(state)?;
        res.set_set_state_phys_val_2(set_state_phys_val_2)?;
        Ok(res)
    }
    /// Returns the raw `PhysValClash` message payload.
    pub fn raw(&self) -> &[u8; 1] {
        &self.raw
    }
    /// Returns the physical value of `Value`.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: -1
    /// - Offset: 1
    #[inline(always)]
    pub fn value_phys_val(&self) -> bool {
        self.value_raw_val() == 0
    }
    /// Returns the raw value of `Value`.
    ///
    /// - Start bit: 0
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn value_raw_val(&self) -> u8 {
        self.raw[0] & 0x01
    }
    /// Sets the raw value of `Value`.
    #[inline(always)]
    pub fn set_value_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0xfe) | (value & 0x01);
    }
    /// Sets the physical value of `Value`.
    #[inline(always)]
    pub fn set_value_phys_val(&mut self, value: bool) -> Result<(), CanError> {
        let value = !value as u8;
        self.raw[0] = (self.raw[0] & 0xfe) | (value & 0x01);
        Ok(())
    }
    /// Returns the value of `Value_phys_val_2`.
    ///
    /// Renamed from `Value_phys_val` to avoid a name clash.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn value_phys_val_2(&self) -> bool {
        self.value_phys_val_2_raw_val() == 1
    }
    /// Returns the raw value of `Value_phys_val_2`.
    ///
    /// - Start bit: 1
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn value_phys_val_2_raw_val(&self) -> u8 {
        (self.raw[0] >> 1) & 0x01
    }
    /// Sets the raw value of `Value_phys_val_2`.
    #[inline(always)]
    pub fn set_value_phys_val_2_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0xfd) | ((value << 1) & 0x02);
    }
    /// Sets the value of `Value_phys_val_2`.
    #[inline(always)]
    pub fn set_value_phys_val_2(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[0] = (self.raw[0] & 0xfd) | ((value << 1) & 0x02);
        Ok(())
    }
    /// Returns the value of `State`.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn state(&self) -> PhysValClashState {
        match self.state_raw_val() {
            0 => PhysValClashState::Off,
            1 => PhysValClashState::On,
            _ => PhysValClashState::Other(self.state_phys_val()),
        }
    }
    /// Returns the physical value of `State`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn state_phys_val(&self) -> bool {
        self.state_raw_val() == 1
    }
    /// Returns the raw value of `State`.
    ///
    /// - Start bit: 2
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn state_raw_val(&self) -> u8 {
        (self.raw[0] >> 2) & 0x01
    }
    /// Sets the raw value of `State`.
    #[inline(always)]
    pub fn set_state_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0xfb) | ((value << 2) & 0x04);
    }
    /// Sets the value of `State`.
    #[inline(always)]
    pub fn set_state(&mut self, value: PhysValClashState) -> Result<(), CanError> {
        let value = match value {
            PhysValClashState::Off => 0,
            PhysValClashState::On => 1,
            PhysValClashState::Other(v) => return self.set_state_phys_val(v),
        };
        self.set_state_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `State`.
    #[inline(always)]
    pub fn set_state_phys_val(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[0] = (self.raw[0] & 0xfb) | ((value << 2) & 0x04);
        Ok(())
    }
    /// Returns the value of `set_State_phys_val_2`.
    ///
    /// Renamed from `set_State_phys_val` to avoid a name clash.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn set_state_phys_val_2(&self) -> bool {
        self.set_state_phys_val_2_raw_val() == 1
    }
    /// Returns the raw value of `set_State_phys_val_2`.
    ///
    /// - Start bit: 3
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn set_state_phys_val_2_raw_val(&self) -> u8 {
        (self.raw[0] >> 3) & 0x01
    }
    /// Sets the raw value of `set_State_phys_val_2`.
    #[inline(always)]
    pub fn set_set_state_phys_val_2_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0xf7) | ((value << 3) & 0x08);
    }
    /// Sets the value of `set_State_phys_val_2`.
    #[inline(always)]
    pub fn set_set_state_phys_val_2(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[0] = (self.raw[0] & 0xf7) | ((value << 3) & 0x08);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for PhysValClash {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 1 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 1];
        raw.copy_from_slice(&payload[..1]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for PhysValClash {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for PhysValClash {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("PhysValClash")
                .field("value", &self.value_phys_val())
                .field("value_phys_val_2", &self.value_phys_val_2())
                .field("state", &self.state())
                .field("set_state_phys_val_2", &self.set_state_phys_val_2())
                .finish()
        } else {
            f.debug_tuple("PhysValClash").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for PhysValClash {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "PhysValClash {{ Value={:?} Value_phys_val_2={:?} State={:?} set_State_phys_val_2={:?} }}",
            self.value_phys_val(), self.value_phys_val_2(), self.state(), self
            .set_state_phys_val_2(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for PhysValClash {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        PhysValClash::new(
                u.int_in_range(0..=1)? == 1,
                u.int_in_range(0..=1)? == 1,
                PhysValClashState::Other(u.int_in_range(0..=1)? == 1),
                u.int_in_range(0..=1)? == 1,
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for State
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum PhysValClashState {
    Off,
    On,
    /// The physical value, if the raw value has no description.
    Other(bool),
}
impl From<PhysValClashState> for bool {
    fn from(val: PhysValClashState) -> bool {
        match val {
            PhysValClashState::Off => false,
            PhysValClashState::On => true,
            PhysValClashState::Other(x) => x,
        }
    }
}
/// RepeatedClash
///
/// - Standard ID: 1374 (0x55e)
/// - Size: 2 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct RepeatedClash {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 2],
}
impl RepeatedClash {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x55e).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 2;
    pub const RAW_2_MIN: u8 = 0_u8;
    pub const RAW_2_MAX: u8 = 255_u8;
    pub const RAW_3_MIN: u8 = 0_u8;
    pub const RAW_3_MAX: u8 = 255_u8;
    /// Constructs a new `RepeatedClash` message from values.
    pub fn new(raw_2: RepeatedClashRaw2, raw_3: u8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 2] };
        res.set_raw_2(raw_2)?;
        res.set_raw_3(raw_3)?;
        Ok(res)
    }
    /// Returns the raw `RepeatedClash` message payload.
    pub fn raw(&self) -> &[u8; 2] {
        &self.raw
    }
    /// Returns the value of `Raw_2`.
    ///
    /// Renamed from `Raw` to avoid a name clash.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn raw_2(&self) -> RepeatedClashRaw2 {
        match self.raw_2_raw_val() {
            1 => RepeatedClashRaw2::OfFirst,
            _ => RepeatedClashRaw2::Other(self.raw_2_phys_val()),
        }
    }
    /// Returns the physical value of `Raw_2`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn raw_2_phys_val(&self) -> u8 {
        self.raw_2_raw_val()
    }
    /// Returns the raw value of `Raw_2`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn raw_2_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `Raw_2`.
    #[inline(always)]
    pub fn set_raw_2_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Sets the value of `Raw_2`.
    #[inline(always)]
    pub fn set_raw_2(&mut self, value: RepeatedClashRaw2) -> Result<(), CanError> {
        let value = match value {
            RepeatedClashRaw2::OfFirst => 1,
            RepeatedClashRaw2::Other(v) => return self.set_raw_2_phys_val(v),
        };
        self.set_raw_2_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `Raw_2`.
    #[inline(always)]
    pub fn set_raw_2_phys_val(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: RepeatedClash::MESSAGE_ID,
                signal: Some("Raw_2"),
            });
        }
        self.raw[0] = value;
        Ok(())
    }
    /// Returns the value of `Raw_3`.
    ///
    /// Renamed from `Raw` to avoid a name clash.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn raw_3(&self) -> u8 {
        self.raw_3_raw_val()
    }
    /// Returns the raw value of `Raw_3`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn raw_3_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `Raw_3`.
    #[inline(always)]
    pub fn set_raw_3_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Sets the value of `Raw_3`.
    #[inline(always)]
    pub fn set_raw_3(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: RepeatedClash::MESSAGE_ID,
                signal: Some("Raw_3"),
            });
        }
        self.raw[1] = value;
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for RepeatedClash {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 2 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 2];
        raw.copy_from_slice(&payload[..2]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for RepeatedClash {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for RepeatedClash {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("RepeatedClash")
                .field("raw_2", &self.raw_2())
                .field("raw_3", &self.raw_3())
                .finish()
        } else {
            f.debug_tuple("RepeatedClash").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for RepeatedClash {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f, "RepeatedClash {{ Raw_2={:?} Raw_3={:?} }}", self.raw_2(), self.raw_3(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for RepeatedClash {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        RepeatedClash::new(
                RepeatedClashRaw2::Other(u.int_in_range(0..=255)?),
                u.int_in_range(0..=255)?,
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for Raw_2
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum RepeatedClashRaw2 {
    OfFirst,
    /// The physical value, if the raw value has no description.
    Other(u8),
}
impl From<RepeatedClashRaw2> for u8 {
    fn from(val: RepeatedClashRaw2) -> u8 {
        match val {
            RepeatedClashRaw2::OfFirst => 1,
            RepeatedClashRaw2::Other(x) => x,
        }
    }
}
/// RepeatedEnum
///
/// - Standard ID: 1376 (0x560)
/// - Size: 2 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct RepeatedEnum {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 2],
}
impl RepeatedEnum {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x560).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 2;
    pub const SELECTOR_MIN: u8 = 0_u8;
    pub const SELECTOR_MAX: u8 = 1_u8;
    /// Constructs a new `RepeatedEnum` message from values.
    pub fn new(selector: u8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 2] };
        res.set_selector(selector)?;
        Ok(res)
    }
    /// Returns the raw `RepeatedEnum` message payload.
    pub fn raw(&self) -> &[u8; 2] {
        &self.raw
    }
    /// Returns the raw value of `Selector`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn selector_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `Selector`.
    #[allow(dead_code)]
    #[inline(always)]
    fn set_selector_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Selects the active multiplexed sub-message for `Selector`.
    pub fn selector_multiplexed(&self) -> Result<RepeatedEnumSelectorIndex, CanError> {
        match self.selector_raw_val() {
            0 => {
                Ok(
                    RepeatedEnumSelectorIndex::M0(RepeatedEnumSelectorM0 {
                        raw: self.raw,
                    }),
                )
            }
            1 => {
                Ok(
                    RepeatedEnumSelectorIndex::M1(RepeatedEnumSelectorM1 {
                        raw: self.raw,
                    }),
                )
            }
            index => {
                Err(CanError::InvalidMultiplexor {
                    message_id: RepeatedEnum::MESSAGE_ID,
                    multiplexor: index.into(),
                })
            }
        }
    }
    /// Sets the value of `Selector`.
    #[inline(always)]
    fn set_selector(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=1_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: RepeatedEnum::MESSAGE_ID,
                signal: Some("Selector"),
            });
        }
        self.raw[0] = value;
        Ok(())
    }
    /// Sets the raw value of `Selector` to 0, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m0(&mut self, value: RepeatedEnumSelectorM0) -> Result<(), CanError> {
        self.raw[1] = (self.raw[1] & 0xfe) | (value.raw[1] & 0x01);
        self.set_selector_raw_val(0);
        Ok(())
    }
    /// Sets the raw value of `Selector` to 1, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m1(&mut self, value: RepeatedEnumSelectorM1) -> Result<(), CanError> {
        self.raw[1] = (self.raw[1] & 0xfe) | (value.raw[1] & 0x01);
        self.set_selector_raw_val(1);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for RepeatedEnum {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 2 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 2];
        raw.copy_from_slice(&payload[..2]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for RepeatedEnum {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for RepeatedEnum {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("RepeatedEnum").finish()
        } else {
            f.debug_tuple("RepeatedEnum").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for RepeatedEnum {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "RepeatedEnum {{ }}",);
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for RepeatedEnum {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        RepeatedEnum::new(u.int_in_range(0..=1)?)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for Flag
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum RepeatedEnumFlag {
    Off,
    On,
    /// The physical value, if the raw value has no description.
    Other(bool),
}
impl From<RepeatedEnumFlag> for bool {
    fn from(val: RepeatedEnumFlag) -> bool {
        match val {
            RepeatedEnumFlag::Off => false,
            RepeatedEnumFlag::On => true,
            RepeatedEnumFlag::Other(x) => x,
        }
    }
}
/// Defined values for multiplexed signal RepeatedEnum
#[derive(Clone, Copy)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum RepeatedEnumSelectorIndex {
    M0(RepeatedEnumSelectorM0),
    M1(RepeatedEnumSelectorM1),
}
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Copy)]
pub struct RepeatedEnumSelectorM0 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 2],
}
impl Default for RepeatedEnumSelectorM0 {
    fn default() -> Self {
        Self::new()
    }
}
impl RepeatedEnumSelectorM0 {
    pub fn new() -> Self {
        Self { raw: [0x00; 2] }
    }
    /// Returns the value of `Flag`.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn flag(&self) -> RepeatedEnumFlag {
        match self.flag_raw_val() {
            0 => RepeatedEnumFlag::Off,
            1 => RepeatedEnumFlag::On,
            _ => RepeatedEnumFlag::Other(self.flag_phys_val()),
        }
    }
    /// Returns the physical value of `Flag`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn flag_phys_val(&self) -> bool {
        self.flag_raw_val() == 1
    }
    /// Returns the raw value of `Flag`.
    ///
    /// - Start bit: 8
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn flag_raw_val(&self) -> u8 {
        self.raw[1] & 0x01
    }
    /// Sets the raw value of `Flag`.
    #[inline(always)]
    pub fn set_flag_raw_val(&mut self, value: u8) {
        self.raw[1] = (self.raw[1] & 0xfe) | (value & 0x01);
    }
    /// Sets the value of `Flag`.
    #[inline(always)]
    pub fn set_flag(&mut self, value: RepeatedEnumFlag) -> Result<(), CanError> {
        let value = match value {
            RepeatedEnumFlag::Off => 0,
            RepeatedEnumFlag::On => 1,
            RepeatedEnumFlag::Other(v) => return self.set_flag_phys_val(v),
        };
        self.set_flag_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `Flag`.
    #[inline(always)]
    pub fn set_flag_phys_val(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[1] = (self.raw[1] & 0xfe) | (value & 0x01);
        Ok(())
    }
}
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Copy)]
pub struct RepeatedEnumSelectorM1 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 2],
}
impl Default for RepeatedEnumSelectorM1 {
    fn default() -> Self {
        Self::new()
    }
}
impl RepeatedEnumSelectorM1 {
    pub fn new() -> Self {
        Self { raw: [0x00; 2] }
    }
    /// Returns the value of `Flag`.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn flag(&self) -> RepeatedEnumFlag {
        match self.flag_raw_val() {
            0 => RepeatedEnumFlag::Off,
            1 => RepeatedEnumFlag::On,
            _ => RepeatedEnumFlag::Other(self.flag_phys_val()),
        }
    }
    /// Returns the physical value of `Flag`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn flag_phys_val(&self) -> bool {
        self.flag_raw_val() == 1
    }
    /// Returns the raw value of `Flag`.
    ///
    /// - Start bit: 8
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn flag_raw_val(&self) -> u8 {
        self.raw[1] & 0x01
    }
    /// Sets the raw value of `Flag`.
    #[inline(always)]
    pub fn set_flag_raw_val(&mut self, value: u8) {
        self.raw[1] = (self.raw[1] & 0xfe) | (value & 0x01);
    }
    /// Sets the value of `Flag`.
    #[inline(always)]
    pub fn set_flag(&mut self, value: RepeatedEnumFlag) -> Result<(), CanError> {
        let value = match value {
            RepeatedEnumFlag::Off => 0,
            RepeatedEnumFlag::On => 1,
            RepeatedEnumFlag::Other(v) => return self.set_flag_phys_val(v),
        };
        self.set_flag_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `Flag`.
    #[inline(always)]
    pub fn set_flag_phys_val(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[1] = (self.raw[1] & 0xfe) | (value & 0x01);
        Ok(())
    }
}
/// RepeatedInverted
///
/// - Standard ID: 1377 (0x561)
/// - Size: 1 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct RepeatedInverted {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 1],
}
impl RepeatedInverted {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x561).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 1;
    /// Constructs a new `RepeatedInverted` message from values.
    pub fn new(
        value: RepeatedInvertedValue,
        value_2_phys_val: bool,
        set_value_2_phys_val_2: bool,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 1] };
        res.set_value(value)?;
        res.set_value_2_phys_val(value_2_phys_val)?;
        res.set_set_value_2_phys_val_2(set_value_2_phys_val_2)?;
        Ok(res)
    }
    /// Returns the raw `RepeatedInverted` message payload.
    pub fn raw(&self) -> &[u8; 1] {
        &self.raw
    }
    /// Returns the value of `Value`.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn value(&self) -> RepeatedInvertedValue {
        match self.value_raw_val() {
            0 => RepeatedInvertedValue::Active,
            1 => RepeatedInvertedValue::Idle,
            _ => RepeatedInvertedValue::Other(self.value_phys_val()),
        }
    }
    /// Returns the physical value of `Value`, even if the raw value has a description.
    ///
    /// - Factor: -1
    /// - Offset: 1
    #[inline(always)]
    pub fn value_phys_val(&self) -> bool {
        self.value_raw_val() == 0
    }
    /// Returns the raw value of `Value`.
    ///
    /// - Start bit: 0
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn value_raw_val(&self) -> u8 {
        self.raw[0] & 0x01
    }
    /// Sets the raw value of `Value`.
    #[inline(always)]
    pub fn set_value_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0xfe) | (value & 0x01);
    }
    /// Sets the value of `Value`.
    #[inline(always)]
    pub fn set_value(&mut self, value: RepeatedInvertedValue) -> Result<(), CanError> {
        let value = match value {
            RepeatedInvertedValue::Active => 0,
            RepeatedInvertedValue::Idle => 1,
            RepeatedInvertedValue::Other(v) => return self.set_value_phys_val(v),
        };
        self.set_value_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `Value`.
    #[inline(always)]
    pub fn set_value_phys_val(&mut self, value: bool) -> Result<(), CanError> {
        let value = !value as u8;
        self.raw[0] = (self.raw[0] & 0xfe) | (value & 0x01);
        Ok(())
    }
    /// Returns the physical value of `Value_2`.
    ///
    /// Renamed from `Value` to avoid a name clash.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: -1
    /// - Offset: 1
    #[inline(always)]
    pub fn value_2_phys_val(&self) -> bool {
        self.value_2_raw_val() == 0
    }
    /// Returns the raw value of `Value_2`.
    ///
    /// - Start bit: 1
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn value_2_raw_val(&self) -> u8 {
        (self.raw[0] >> 1) & 0x01
    }
    /// Sets the raw value of `Value_2`.
    #[inline(always)]
    pub fn set_value_2_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0xfd) | ((value << 1) & 0x02);
    }
    /// Sets the physical value of `Value_2`.
    #[inline(always)]
    pub fn set_value_2_phys_val(&mut self, value: bool) -> Result<(), CanError> {
        let value = !value as u8;
        self.raw[0] = (self.raw[0] & 0xfd) | ((value << 1) & 0x02);
        Ok(())
    }
    /// Returns the value of `set_Value_2_phys_val_2`.
    ///
    /// Renamed from `set_Value_2_phys_val` to avoid a name clash.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn set_value_2_phys_val_2(&self) -> bool {
        self.set_value_2_phys_val_2_raw_val() == 1
    }
    /// Returns the raw value of `set_Value_2_phys_val_2`.
    ///
    /// - Start bit: 2
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn set_value_2_phys_val_2_raw_val(&self) -> u8 {
        (self.raw[0] >> 2) & 0x01
    }
    /// Sets the raw value of `set_Value_2_phys_val_2`.
    #[inline(always)]
    pub fn set_set_value_2_phys_val_2_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0xfb) | ((value << 2) & 0x04);
    }
    /// Sets the value of `set_Value_2_phys_val_2`.
    #[inline(always)]
    pub fn set_set_value_2_phys_val_2(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[0] = (self.raw[0] & 0xfb) | ((value << 2) & 0x04);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for RepeatedInverted {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 1 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 1];
        raw.copy_from_slice(&payload[..1]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for RepeatedInverted {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for RepeatedInverted {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("RepeatedInverted")
                .field("value", &self.value())
                .field("value_2", &self.value_2_phys_val())
                .field("set_value_2_phys_val_2", &self.set_value_2_phys_val_2())
                .finish()
        } else {
            f.debug_tuple("RepeatedInverted").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for RepeatedInverted {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "RepeatedInverted {{ Value={:?} Value_2={:?} set_Value_2_phys_val_2={:?} }}",
            self.value(), self.value_2_phys_val(), self.set_value_2_phys_val_2(),
        );
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for RepeatedInverted {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        RepeatedInverted::new(
                RepeatedInvertedValue::Other(u.int_in_range(0..=1)? == 1),
                u.int_in_range(0..=1)? == 1,
                u.int_in_range(0..=1)? == 1,
            )
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for Value
#[derive(Clone, Copy, PartialEq)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum RepeatedInvertedValue {
    Active,
    Idle,
    /// The physical value, if the raw value has no description.
    Other(bool),
}
impl RepeatedInvertedValue {
    /// Returns the physical value of `Value`.
    pub fn phys_val(self) -> bool {
        match self {
            RepeatedInvertedValue::Active => true,
            RepeatedInvertedValue::Idle => false,
            RepeatedInvertedValue::Other(x) => x,
        }
    }
}
/// _4MultiplexedNameClash
///
/// - Standard ID: 203 (0xcb)
/// - Size: 4 bytes
/// - Transmitter: SENSOR
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct X4multiplexedNameClash {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 4],
}
impl X4multiplexedNameClash {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0xcb).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 4;
    pub const M0_2_MIN: u8 = 0_u8;
    pub const M0_2_MAX: u8 = 255_u8;
    pub const SELECTOR_MIN: u8 = 0_u8;
    pub const SELECTOR_MAX: u8 = 1_u8;
    pub const VALUE_MIN: u8 = 0_u8;
    pub const VALUE_MAX: u8 = 255_u8;
    pub const VALUE_2_MIN: u8 = 0_u8;
    pub const VALUE_2_MAX: u8 = 255_u8;
    /// Constructs a new `_4MultiplexedNameClash` message from values.
    pub fn new(m0_2: u8, selector: u8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 4] };
        res.set_m0_2(m0_2)?;
        res.set_selector(selector)?;
        Ok(res)
    }
    /// Returns the raw `_4MultiplexedNameClash` message payload.
    pub fn raw(&self) -> &[u8; 4] {
        &self.raw
    }
    /// Returns the value of `M0_2`.
    ///
    /// Renamed from `M0` to avoid a name clash.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn m0_2(&self) -> u8 {
        self.m0_2_raw_val()
    }
    /// Returns the raw value of `M0_2`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn m0_2_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `M0_2`.
    #[inline(always)]
    pub fn set_m0_2_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Sets the value of `M0_2`.
    #[inline(always)]
    pub fn set_m0_2(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: X4multiplexedNameClash::MESSAGE_ID,
                signal: Some("M0_2"),
            });
        }
        self.raw[0] = value;
        Ok(())
    }
    /// Returns the raw value of `Selector`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn selector_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `Selector`.
    #[allow(dead_code)]
    #[inline(always)]
    fn set_selector_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Selects the active multiplexed sub-message for `Selector`.
    pub fn selector_multiplexed(
        &self,
    ) -> Result<X4multiplexedNameClashSelectorIndex, CanError> {
        match self.selector_raw_val() {
            0 => {
                Ok(
                    X4multiplexedNameClashSelectorIndex::M0(X4multiplexedNameClashSelectorM0 {
                        raw: self.raw,
                    }),
                )
            }
            1 => {
                Ok(
                    X4multiplexedNameClashSelectorIndex::M1(X4multiplexedNameClashSelectorM1 {
                        raw: self.raw,
                    }),
                )
            }
            index => {
                Err(CanError::InvalidMultiplexor {
                    message_id: X4multiplexedNameClash::MESSAGE_ID,
                    multiplexor: index.into(),
                })
            }
        }
    }
    /// Sets the value of `Selector`.
    #[inline(always)]
    fn set_selector(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=1_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: X4multiplexedNameClash::MESSAGE_ID,
                signal: Some("Selector"),
            });
        }
        self.raw[1] = value;
        Ok(())
    }
    /// Sets the raw value of `Selector` to 0, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m0(
        &mut self,
        value: X4multiplexedNameClashSelectorM0,
    ) -> Result<(), CanError> {
        self.raw[2] = (self.raw[2] & 0xfe) | (value.raw[2] & 0x01);
        self.raw[3] = value.raw[3];
        self.set_selector_raw_val(0);
        Ok(())
    }
    /// Sets the raw value of `Selector` to 1, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m1(
        &mut self,
        value: X4multiplexedNameClashSelectorM1,
    ) -> Result<(), CanError> {
        self.raw[2] = (self.raw[2] & 0xfe) | (value.raw[2] & 0x01);
        self.raw[3] = value.raw[3];
        self.set_selector_raw_val(1);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for X4multiplexedNameClash {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 4 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 4];
        raw.copy_from_slice(&payload[..4]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for X4multiplexedNameClash {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for X4multiplexedNameClash {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("X4multiplexedNameClash").field("m0_2", &self.m0_2()).finish()
        } else {
            f.debug_tuple("X4multiplexedNameClash").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for X4multiplexedNameClash {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "X4multiplexedNameClash {{ M0_2={:?} }}", self.m0_2(),);
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for X4multiplexedNameClash {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        X4multiplexedNameClash::new(u.int_in_range(0..=255)?, u.int_in_range(0..=1)?)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// Defined values for multiplexed signal _4MultiplexedNameClash
#[derive(Clone, Copy)]
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub enum X4multiplexedNameClashSelectorIndex {
    M0(X4multiplexedNameClashSelectorM0),
    M1(X4multiplexedNameClashSelectorM1),
}
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Copy)]
pub struct X4multiplexedNameClashSelectorM0 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 4],
}
impl Default for X4multiplexedNameClashSelectorM0 {
    fn default() -> Self {
        Self::new()
    }
}
impl X4multiplexedNameClashSelectorM0 {
    pub fn new() -> Self {
        Self { raw: [0x00; 4] }
    }
    /// Returns the value of `Flag`.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn flag(&self) -> bool {
        self.flag_raw_val() == 1
    }
    /// Returns the raw value of `Flag`.
    ///
    /// - Start bit: 16
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn flag_raw_val(&self) -> u8 {
        self.raw[2] & 0x01
    }
    /// Sets the raw value of `Flag`.
    #[inline(always)]
    pub fn set_flag_raw_val(&mut self, value: u8) {
        self.raw[2] = (self.raw[2] & 0xfe) | (value & 0x01);
    }
    /// Sets the value of `Flag`.
    #[inline(always)]
    pub fn set_flag(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[2] = (self.raw[2] & 0xfe) | (value & 0x01);
        Ok(())
    }
    /// Returns the value of `Value`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn value(&self) -> u8 {
        self.value_raw_val()
    }
    /// Returns the raw value of `Value`.
    ///
    /// - Start bit: 24
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn value_raw_val(&self) -> u8 {
        self.raw[3]
    }
    /// Sets the raw value of `Value`.
    #[inline(always)]
    pub fn set_value_raw_val(&mut self, value: u8) {
        self.raw[3] = value;
    }
    /// Sets the value of `Value`.
    #[inline(always)]
    pub fn set_value(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: X4multiplexedNameClash::MESSAGE_ID,
                signal: Some("Value"),
            });
        }
        self.raw[3] = value;
        Ok(())
    }
}
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[derive(Clone, Copy)]
pub struct X4multiplexedNameClashSelectorM1 {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 4],
}
impl Default for X4multiplexedNameClashSelectorM1 {
    fn default() -> Self {
        Self::new()
    }
}
impl X4multiplexedNameClashSelectorM1 {
    pub fn new() -> Self {
        Self { raw: [0x00; 4] }
    }
    /// Returns the value of `FLAG`.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn flag(&self) -> bool {
        self.flag_raw_val() == 1
    }
    /// Returns the raw value of `FLAG`.
    ///
    /// - Start bit: 16
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn flag_raw_val(&self) -> u8 {
        self.raw[2] & 0x01
    }
    /// Sets the raw value of `FLAG`.
    #[inline(always)]
    pub fn set_flag_raw_val(&mut self, value: u8) {
        self.raw[2] = (self.raw[2] & 0xfe) | (value & 0x01);
    }
    /// Sets the value of `FLAG`.
    #[inline(always)]
    pub fn set_flag(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[2] = (self.raw[2] & 0xfe) | (value & 0x01);
        Ok(())
    }
    /// Returns the value of `VALUE_2`.
    ///
    /// Renamed from `VALUE` to avoid a name clash.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn value_2(&self) -> u8 {
        self.value_2_raw_val()
    }
    /// Returns the raw value of `VALUE_2`.
    ///
    /// - Start bit: 24
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn value_2_raw_val(&self) -> u8 {
        self.raw[3]
    }
    /// Sets the raw value of `VALUE_2`.
    #[inline(always)]
    pub fn set_value_2_raw_val(&mut self, value: u8) {
        self.raw[3] = value;
    }
    /// Sets the value of `VALUE_2`.
    #[inline(always)]
    pub fn set_value_2(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=255_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: X4multiplexedNameClash::MESSAGE_ID,
                signal: Some("VALUE_2"),
            });
        }
        self.raw[3] = value;
        Ok(())
    }
}
/// MsgWithoutSignals
///
/// - Standard ID: 513 (0x201)
/// - Size: 8 bytes
/// - Transmitter: Ipsum
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct MsgWithoutSignals {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 8],
}
impl MsgWithoutSignals {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x201).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    /// Constructs a new `MsgWithoutSignals` message from values.
    pub fn new() -> Result<Self, CanError> {
        let res = Self { raw: [0x00; 8] };
        Ok(res)
    }
    /// Returns the raw `MsgWithoutSignals` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
}
impl core::convert::TryFrom<&[u8]> for MsgWithoutSignals {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for MsgWithoutSignals {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for MsgWithoutSignals {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("MsgWithoutSignals").finish()
        } else {
            f.debug_tuple("MsgWithoutSignals").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MsgWithoutSignals {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "MsgWithoutSignals {{ }}",);
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for MsgWithoutSignals {
    fn arbitrary(_u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        MsgWithoutSignals::new().map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// TruncatedBeSignal
///
/// - Standard ID: 809 (0x329)
/// - Size: 8 bytes
/// - Transmitter: Ipsum
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct TruncatedBeSignal {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 8],
}
impl TruncatedBeSignal {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x329).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const FOO_MIN: i16 = -100_i16;
    pub const FOO_MAX: i16 = 100_i16;
    /// Constructs a new `TruncatedBeSignal` message from values.
    pub fn new(foo: i16) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_foo(foo)?;
        Ok(res)
    }
    /// Returns the raw `TruncatedBeSignal` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `Foo`.
    ///
    /// - Min: -100
    /// - Max: 100
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn foo(&self) -> i16 {
        self.foo_raw_val()
    }
    /// Returns the raw value of `Foo`.
    ///
    /// - Start bit: 0
    /// - Signal size: 12 bits
    /// - Byte order: BigEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn foo_raw_val(&self) -> i16 {
        (((u16::from(self.raw[0] & 0x01) << 11) | (u16::from(self.raw[1]) << 3)
            | u16::from(self.raw[2] >> 5))
            .cast_signed() << 4) >> 4
    }
    /// Sets the raw value of `Foo`.
    #[inline(always)]
    pub fn set_foo_raw_val(&mut self, value: i16) {
        let value = u16::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = (self.raw[0] & 0xfe) | ((value >> 11).to_le_bytes()[0] & 0x01);
        self.raw[1] = (value >> 3).to_le_bytes()[0];
        self.raw[2] = (self.raw[2] & 0x1f) | ((value.to_le_bytes()[0] << 5) & 0xe0);
    }
    /// Sets the value of `Foo`.
    #[inline(always)]
    pub fn set_foo(&mut self, value: i16) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(-100_i16..=100_i16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: TruncatedBeSignal::MESSAGE_ID,
                signal: Some("Foo"),
            });
        }
        if !(-2048..=2047).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: TruncatedBeSignal::MESSAGE_ID,
                signal: Some("Foo"),
            });
        }
        let value = u16::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = (self.raw[0] & 0xfe) | ((value >> 11).to_le_bytes()[0] & 0x01);
        self.raw[1] = (value >> 3).to_le_bytes()[0];
        self.raw[2] = (self.raw[2] & 0x1f) | ((value.to_le_bytes()[0] << 5) & 0xe0);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for TruncatedBeSignal {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for TruncatedBeSignal {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for TruncatedBeSignal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("TruncatedBeSignal").field("foo", &self.foo()).finish()
        } else {
            f.debug_tuple("TruncatedBeSignal").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for TruncatedBeSignal {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "TruncatedBeSignal {{ Foo={:?} }}", self.foo(),);
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for TruncatedBeSignal {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        TruncatedBeSignal::new(u.int_in_range(-100..=100)?)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// TruncatedLeSignal
///
/// - Standard ID: 810 (0x32a)
/// - Size: 8 bytes
/// - Transmitter: Ipsum
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct TruncatedLeSignal {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 8],
}
impl TruncatedLeSignal {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x32a).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const FOO_MIN: i16 = -100_i16;
    pub const FOO_MAX: i16 = 100_i16;
    /// Constructs a new `TruncatedLeSignal` message from values.
    pub fn new(foo: i16) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_foo(foo)?;
        Ok(res)
    }
    /// Returns the raw `TruncatedLeSignal` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `Foo`.
    ///
    /// - Min: -100
    /// - Max: 100
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn foo(&self) -> i16 {
        self.foo_raw_val()
    }
    /// Returns the raw value of `Foo`.
    ///
    /// - Start bit: 0
    /// - Signal size: 12 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn foo_raw_val(&self) -> i16 {
        ((u16::from(self.raw[0]) | (u16::from(self.raw[1] & 0x0f) << 8)).cast_signed()
            << 4) >> 4
    }
    /// Sets the raw value of `Foo`.
    #[inline(always)]
    pub fn set_foo_raw_val(&mut self, value: i16) {
        let value = u16::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (self.raw[1] & 0xf0) | ((value >> 8).to_le_bytes()[0] & 0x0f);
    }
    /// Sets the value of `Foo`.
    #[inline(always)]
    pub fn set_foo(&mut self, value: i16) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(-100_i16..=100_i16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: TruncatedLeSignal::MESSAGE_ID,
                signal: Some("Foo"),
            });
        }
        if !(-2048..=2047).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: TruncatedLeSignal::MESSAGE_ID,
                signal: Some("Foo"),
            });
        }
        let value = u16::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (self.raw[1] & 0xf0) | ((value >> 8).to_le_bytes()[0] & 0x0f);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for TruncatedLeSignal {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for TruncatedLeSignal {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for TruncatedLeSignal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("TruncatedLeSignal").field("foo", &self.foo()).finish()
        } else {
            f.debug_tuple("TruncatedLeSignal").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for TruncatedLeSignal {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "TruncatedLeSignal {{ Foo={:?} }}", self.foo(),);
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for TruncatedLeSignal {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        TruncatedLeSignal::new(u.int_in_range(-100..=100)?)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
/// MsgExtendedId
///
/// - Extended ID: 4660 (0x1234)
/// - Size: 8 bytes
/// - Transmitter: Sit
#[derive(Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", derive(Deserialize))]
pub struct MsgExtendedId {
    #[cfg_attr(feature = "serde", serde(with = "serde_bytes"))]
    raw: [u8; 8],
}
impl MsgExtendedId {
    pub const MESSAGE_ID: embedded_can::Id = Id::Extended(
        ExtendedId::new(0x1234).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const DUMMY_MIN: u8 = 0_u8;
    pub const DUMMY_MAX: u8 = 3_u8;
    /// Constructs a new `MsgExtendedId` message from values.
    pub fn new(dummy: u8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_dummy(dummy)?;
        Ok(res)
    }
    /// Returns the raw `MsgExtendedId` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `Dummy`.
    ///
    /// - Min: 0
    /// - Max: 3
    /// - Unit: Not specified
    /// - Receivers: XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn dummy(&self) -> u8 {
        self.dummy_raw_val()
    }
    /// Returns the raw value of `Dummy`.
    ///
    /// - Start bit: 15
    /// - Signal size: 2 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn dummy_raw_val(&self) -> u8 {
        self.raw[1] >> 6
    }
    /// Sets the raw value of `Dummy`.
    #[inline(always)]
    pub fn set_dummy_raw_val(&mut self, value: u8) {
        self.raw[1] = (self.raw[1] & 0x3f) | ((value << 6) & 0xc0);
    }
    /// Sets the value of `Dummy`.
    #[inline(always)]
    pub fn set_dummy(&mut self, value: u8) -> Result<(), CanError> {
        #[cfg(feature = "range_checks")]
        if !(0_u8..=3_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MsgExtendedId::MESSAGE_ID,
                signal: Some("Dummy"),
            });
        }
        if !(0..=3).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MsgExtendedId::MESSAGE_ID,
                signal: Some("Dummy"),
            });
        }
        self.raw[1] = (self.raw[1] & 0x3f) | ((value << 6) & 0xc0);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for MsgExtendedId {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 8 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 8];
        raw.copy_from_slice(&payload[..8]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for MsgExtendedId {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        None
    }
    fn is_extended(&self) -> bool {
        match Self::MESSAGE_ID {
            Id::Standard(_) => false,
            Id::Extended(_) => true,
        }
    }
    fn is_remote_frame(&self) -> bool {
        false
    }
    fn id(&self) -> Id {
        Self::MESSAGE_ID
    }
    fn dlc(&self) -> usize {
        self.raw.len()
    }
    fn data(&self) -> &[u8] {
        &self.raw
    }
}
impl core::fmt::Debug for MsgExtendedId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if f.alternate() {
            f.debug_struct("MsgExtendedId").field("dummy", &self.dummy()).finish()
        } else {
            f.debug_tuple("MsgExtendedId").field(&self.raw).finish()
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for MsgExtendedId {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "MsgExtendedId {{ Dummy={:?} }}", self.dummy(),);
    }
}
#[cfg(feature = "arb")]
impl<'a> Arbitrary<'a> for MsgExtendedId {
    fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self, arbitrary::Error> {
        MsgExtendedId::new(u.int_in_range(0..=3)?)
            .map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanError {
    UnknownMessageId(embedded_can::Id),
    /// Signal parameter is not within the range
    /// defined in the dbc
    ParameterOutOfRange {
        /// dbc message id
        message_id: embedded_can::Id,
        /// dbc signal name, with a number if it was renamed to avoid a name clash.
        /// `None` if `error_signal_names` is disabled in the code generator.
        signal: Option<&'static str>,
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
#[cfg(feature = "defmt")]
impl defmt::Format for CanError {
    fn format(&self, f: defmt::Formatter) {
        struct FormatId<'a>(&'a Id);
        impl defmt::Format for FormatId<'_> {
            fn format(&self, f: defmt::Formatter) {
                match self.0 {
                    Id::Standard(id) => {
                        defmt::write!(f, "Standard({=u16:#x})", id.as_raw());
                    }
                    Id::Extended(id) => {
                        defmt::write!(f, "Extended({=u32:#x})", id.as_raw());
                    }
                }
            }
        }
        match self {
            Self::UnknownMessageId(id) => {
                defmt::write!(f, "UnknownMessageId({})", FormatId(id));
            }
            Self::ParameterOutOfRange { message_id, signal } => {
                defmt::write!(
                    f, "ParameterOutOfRange {{ message_id: {}, signal: {} }}",
                    FormatId(message_id), signal
                );
            }
            Self::InvalidPayloadSize => {
                defmt::write!(f, "InvalidPayloadSize");
            }
            Self::InvalidMultiplexor { message_id, multiplexor } => {
                defmt::write!(
                    f, "InvalidMultiplexor {{ message_id: {}, multiplexor: {=i64} }}",
                    FormatId(message_id), multiplexor
                );
            }
        }
    }
}
#[cfg(feature = "std")]
impl core::error::Error for CanError {}
#[cfg(feature = "arb")]
trait UnstructuredFloatExt<T> {
    fn float_in_range(
        &mut self,
        range: core::ops::RangeInclusive<T>,
    ) -> arbitrary::Result<T>;
}
#[cfg(feature = "arb")]
impl UnstructuredFloatExt<f32> for arbitrary::Unstructured<'_> {
    fn float_in_range(
        &mut self,
        range: core::ops::RangeInclusive<f32>,
    ) -> arbitrary::Result<f32> {
        let min = range.start();
        let max = range.end();
        let steps = u32::MAX;
        let random_int: u32 = self.int_in_range(0..=steps)?;
        let ratio = (random_int as f32) / (steps as f32);
        let random = min * (1.0 - ratio) + max * ratio;
        Ok(random.clamp(*min, *max))
    }
}
#[cfg(feature = "arb")]
impl UnstructuredFloatExt<f64> for arbitrary::Unstructured<'_> {
    fn float_in_range(
        &mut self,
        range: core::ops::RangeInclusive<f64>,
    ) -> arbitrary::Result<f64> {
        let min = range.start();
        let max = range.end();
        let steps = u32::MAX;
        let random_int: u32 = self.int_in_range(0..=steps)?;
        let ratio = (f64::from(random_int)) / (f64::from(steps));
        let random = min * (1.0 - ratio) + max * ratio;
        Ok(random.clamp(*min, *max))
    }
}
