/// The name of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_NAME: &str = "DBC_template";
/// The version of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_VERSION: &str = "1.0";
#[allow(unused_imports)]
use embedded_can::{Id, StandardId, ExtendedId};
/// All messages
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::pedantic,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[derive(Clone)]
pub enum Messages {
    /// CANMultiplexed
    CanMultiplexed(CanMultiplexed),
    /// CANMessage
    CanMessage(CanMessage),
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::pedantic,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
impl Messages {
    /// Read message from CAN frame
    #[inline(never)]
    pub fn from_can_message(id: Id, payload: &[u8]) -> Result<Self, CanError> {
        let res = match id {
            CanMultiplexed::MESSAGE_ID => {
                Messages::CanMultiplexed(CanMultiplexed::try_from(payload)?)
            }
            CanMessage::MESSAGE_ID => {
                Messages::CanMessage(CanMessage::try_from(payload)?)
            }
            id => return Err(CanError::UnknownMessageId(id)),
        };
        Ok(res)
    }
}
/// CANMultiplexed
///
/// - Extended ID: 4321 (0x10e1)
/// - Size: 2 bytes
/// - Transmitter: Node0
///
/// Multiplexed CAN-Message
#[allow(clippy::pedantic)]
#[derive(Clone, Copy)]
pub struct CanMultiplexed {
    raw: [u8; 2],
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::pedantic,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
impl CanMultiplexed {
    pub const MESSAGE_ID: embedded_can::Id = Id::Extended(
        ExtendedId::new(0x10e1).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 2;
    pub const VALUE1_MIN: u8 = 0_u8;
    pub const VALUE1_MAX: u8 = 0_u8;
    pub const VALUE0_MIN: u8 = 0_u8;
    pub const VALUE0_MAX: u8 = 0_u8;
    pub const MULTIPLEXER_MIN: u8 = 0_u8;
    pub const MULTIPLEXER_MAX: u8 = 0_u8;
    /// Constructs a new `CANMultiplexed` message from values.
    pub fn new(multiplexer: u8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 2] };
        res.set_multiplexer(multiplexer)?;
        Ok(res)
    }
    /// Returns the raw `CANMultiplexed` message payload.
    pub fn raw(&self) -> &[u8; 2] {
        &self.raw
    }
    /// Returns the raw value of `Multiplexer`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn multiplexer_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `Multiplexer`.
    #[allow(dead_code)]
    #[inline(always)]
    fn set_multiplexer_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Selects the active multiplexed sub-message for `Multiplexer`.
    pub fn multiplexer_multiplexed(
        &mut self,
    ) -> Result<CanMultiplexedMultiplexerIndex, CanError> {
        match self.multiplexer_raw_val() {
            0 => {
                Ok(
                    CanMultiplexedMultiplexerIndex::M0(CanMultiplexedMultiplexerM0 {
                        raw: self.raw,
                    }),
                )
            }
            1 => {
                Ok(
                    CanMultiplexedMultiplexerIndex::M1(CanMultiplexedMultiplexerM1 {
                        raw: self.raw,
                    }),
                )
            }
            multiplexor => {
                Err(CanError::InvalidMultiplexor {
                    message_id: CanMultiplexed::MESSAGE_ID,
                    multiplexor: multiplexor.into(),
                })
            }
        }
    }
    /// Sets the value of `Multiplexer`.
    #[inline(always)]
    fn set_multiplexer(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: CanMultiplexed::MESSAGE_ID,
            });
        }
        self.raw[0] = value;
        Ok(())
    }
    /// Sets the value of `Multiplexer`.
    #[inline(always)]
    pub fn set_m0(
        &mut self,
        value: CanMultiplexedMultiplexerM0,
    ) -> Result<(), CanError> {
        for (dst, src) in self.raw.iter_mut().zip(value.raw.iter()) {
            *dst |= *src;
        }
        self.set_multiplexer(0)?;
        Ok(())
    }
    /// Sets the value of `Multiplexer`.
    #[inline(always)]
    pub fn set_m1(
        &mut self,
        value: CanMultiplexedMultiplexerM1,
    ) -> Result<(), CanError> {
        for (dst, src) in self.raw.iter_mut().zip(value.raw.iter()) {
            *dst |= *src;
        }
        self.set_multiplexer(1)?;
        Ok(())
    }
}
#[allow(clippy::pedantic)]
impl core::convert::TryFrom<&[u8]> for CanMultiplexed {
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
#[allow(clippy::pedantic)]
impl embedded_can::Frame for CanMultiplexed {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        unimplemented!()
    }
    fn is_extended(&self) -> bool {
        match self.id() {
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
/// Defined values for Value1
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::pedantic,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[derive(Clone, Copy, PartialEq)]
pub enum CanMultiplexedValue1 {
    Three,
    Two,
    One,
    Zero,
    _Other(u8),
}
#[allow(clippy::pedantic)]
impl From<CanMultiplexedValue1> for u8 {
    fn from(val: CanMultiplexedValue1) -> u8 {
        match val {
            CanMultiplexedValue1::Three => 3,
            CanMultiplexedValue1::Two => 2,
            CanMultiplexedValue1::One => 1,
            CanMultiplexedValue1::Zero => 0,
            CanMultiplexedValue1::_Other(x) => x,
        }
    }
}
/// Defined values for Value0
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::pedantic,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[derive(Clone, Copy, PartialEq)]
pub enum CanMultiplexedValue0 {
    Value2,
    Value1,
    Value0,
    _Other(u8),
}
#[allow(clippy::pedantic)]
impl From<CanMultiplexedValue0> for u8 {
    fn from(val: CanMultiplexedValue0) -> u8 {
        match val {
            CanMultiplexedValue0::Value2 => 2,
            CanMultiplexedValue0::Value1 => 1,
            CanMultiplexedValue0::Value0 => 0,
            CanMultiplexedValue0::_Other(x) => x,
        }
    }
}
/// Defined values for multiplexed signal CANMultiplexed
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::pedantic,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
pub enum CanMultiplexedMultiplexerIndex {
    M0(CanMultiplexedMultiplexerM0),
    M1(CanMultiplexedMultiplexerM1),
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::pedantic,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[derive(Default)]
pub struct CanMultiplexedMultiplexerM0 {
    raw: [u8; 2],
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::pedantic,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
impl CanMultiplexedMultiplexerM0 {
    pub fn new() -> Self {
        Self { raw: [0u8; 2] }
    }
    /// Returns the value of `Value0`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Node0
    #[inline(always)]
    pub fn value0(&self) -> CanMultiplexedValue0 {
        let signal = self.raw[1];
        match signal {
            2 => CanMultiplexedValue0::Value2,
            1 => CanMultiplexedValue0::Value1,
            0 => CanMultiplexedValue0::Value0,
            _ => CanMultiplexedValue0::_Other(self.value0_phys_val()),
        }
    }
    #[inline(always)]
    fn value0_phys_val(&self) -> u8 {
        self.value0_raw_val()
    }
    /// Returns the raw value of `Value0`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn value0_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `Value0`.
    #[inline(always)]
    pub fn set_value0_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Sets the value of `Value0`.
    #[inline(always)]
    pub fn set_value0(&mut self, value: CanMultiplexedValue0) -> Result<(), CanError> {
        let value = u8::from(value);
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: CanMultiplexed::MESSAGE_ID,
            });
        }
        self.raw[1] = value;
        Ok(())
    }
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::pedantic,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
#[derive(Default)]
pub struct CanMultiplexedMultiplexerM1 {
    raw: [u8; 2],
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::pedantic,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
impl CanMultiplexedMultiplexerM1 {
    pub fn new() -> Self {
        Self { raw: [0u8; 2] }
    }
    /// Returns the value of `Value1`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Node1
    #[inline(always)]
    pub fn value1(&self) -> CanMultiplexedValue1 {
        let signal = self.raw[1];
        match signal {
            3 => CanMultiplexedValue1::Three,
            2 => CanMultiplexedValue1::Two,
            1 => CanMultiplexedValue1::One,
            0 => CanMultiplexedValue1::Zero,
            _ => CanMultiplexedValue1::_Other(self.value1_phys_val()),
        }
    }
    #[inline(always)]
    fn value1_phys_val(&self) -> u8 {
        self.value1_raw_val()
    }
    /// Returns the raw value of `Value1`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn value1_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `Value1`.
    #[inline(always)]
    pub fn set_value1_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Sets the value of `Value1`.
    #[inline(always)]
    pub fn set_value1(&mut self, value: CanMultiplexedValue1) -> Result<(), CanError> {
        let value = u8::from(value);
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: CanMultiplexed::MESSAGE_ID,
            });
        }
        self.raw[1] = value;
        Ok(())
    }
}
/// CANMessage
///
/// - Standard ID: 1234 (0x4d2)
/// - Size: 8 bytes
/// - Transmitter: Node0
#[allow(clippy::pedantic)]
#[derive(Clone, Copy)]
pub struct CanMessage {
    raw: [u8; 8],
}
#[allow(
    clippy::absurd_extreme_comparisons,
    clippy::excessive_precision,
    clippy::manual_range_contains,
    clippy::pedantic,
    clippy::unnecessary_cast,
    clippy::useless_conversion,
    unused_comparisons,
    unused_variables,
)]
impl CanMessage {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x4d2).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const SIGNAL1_MIN: u64 = 0_u64;
    pub const SIGNAL1_MAX: u64 = 100_u64;
    pub const SIGNAL0_MIN: i32 = 0_i32;
    pub const SIGNAL0_MAX: i32 = 0_i32;
    /// Constructs a new `CANMessage` message from values.
    pub fn new(signal1: u64, signal0: i32) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_signal1(signal1)?;
        res.set_signal0(signal0)?;
        Ok(res)
    }
    /// Returns the raw `CANMessage` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `Signal1`.
    ///
    /// - Min: 0
    /// - Max: 100
    /// - Unit: "%"
    /// - Receivers: Node1, Node2
    /// - Factor: 100
    /// - Offset: 0
    #[inline(always)]
    pub fn signal1(&self) -> u64 {
        let signal = u32::from(self.raw[4]) | (u32::from(self.raw[5]) << 8)
            | (u32::from(self.raw[6]) << 16) | (u32::from(self.raw[7]) << 24);
        let factor = 100;
        u64::from(signal).saturating_mul(factor).saturating_add(0)
    }
    /// Returns the raw value of `Signal1`.
    ///
    /// - Start bit: 32
    /// - Signal size: 32 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn signal1_raw_val(&self) -> u32 {
        u32::from(self.raw[4]) | (u32::from(self.raw[5]) << 8)
            | (u32::from(self.raw[6]) << 16) | (u32::from(self.raw[7]) << 24)
    }
    /// Sets the raw value of `Signal1`.
    #[inline(always)]
    pub fn set_signal1_raw_val(&mut self, value: u32) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        self.raw[6] = (value >> 16).to_le_bytes()[0];
        self.raw[7] = (value >> 24).to_le_bytes()[0];
    }
    /// Sets the value of `Signal1`.
    #[inline(always)]
    pub fn set_signal1(&mut self, value: u64) -> Result<(), CanError> {
        if value < 0_u64 || 100_u64 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: CanMessage::MESSAGE_ID,
            });
        }
        let factor = 100;
        let value = value
            .checked_sub(0)
            .and_then(|v| v.checked_div(factor))
            .filter(|v| (0..=4294967295).contains(v))
            .ok_or(CanError::ParameterOutOfRange {
                message_id: CanMessage::MESSAGE_ID,
            })?;
        let value = value as u32;
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        self.raw[6] = (value >> 16).to_le_bytes()[0];
        self.raw[7] = (value >> 24).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `Signal0`.
    ///
    /// First signal in this message
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Node1, Node2
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn signal0(&self) -> i32 {
        self.signal0_raw_val()
    }
    /// Returns the raw value of `Signal0`.
    ///
    /// - Start bit: 0
    /// - Signal size: 32 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn signal0_raw_val(&self) -> i32 {
        (u32::from(self.raw[0]) | (u32::from(self.raw[1]) << 8)
            | (u32::from(self.raw[2]) << 16) | (u32::from(self.raw[3]) << 24))
            .cast_signed()
    }
    /// Sets the raw value of `Signal0`.
    #[inline(always)]
    pub fn set_signal0_raw_val(&mut self, value: i32) {
        let value = u32::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
        self.raw[2] = (value >> 16).to_le_bytes()[0];
        self.raw[3] = (value >> 24).to_le_bytes()[0];
    }
    /// Sets the value of `Signal0`.
    #[inline(always)]
    pub fn set_signal0(&mut self, value: i32) -> Result<(), CanError> {
        if value < 0_i32 || 0_i32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: CanMessage::MESSAGE_ID,
            });
        }
        let value = u32::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
        self.raw[2] = (value >> 16).to_le_bytes()[0];
        self.raw[3] = (value >> 24).to_le_bytes()[0];
        Ok(())
    }
}
#[allow(clippy::pedantic)]
impl core::convert::TryFrom<&[u8]> for CanMessage {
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
#[allow(clippy::pedantic)]
impl embedded_can::Frame for CanMessage {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        unimplemented!()
    }
    fn is_extended(&self) -> bool {
        match self.id() {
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
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanError {
    UnknownMessageId(embedded_can::Id),
    /// Signal parameter is not within the range
    /// defined in the dbc
    ParameterOutOfRange {
        /// dbc message id
        message_id: embedded_can::Id,
    },
    InvalidPayloadSize,
    /// Multiplexor value not defined in the dbc
    InvalidMultiplexor {
        /// dbc message id
        message_id: embedded_can::Id,
        /// Multiplexor value not defined in the dbc
        multiplexor: u16,
    },
}
impl core::fmt::Display for CanError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self:?}")
    }
}


#[allow(dead_code)]
fn main() {}
