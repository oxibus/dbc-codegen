/// The name of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_NAME: &str = "floating_point_use_float";
/// The version of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_VERSION: &str = "";
#[allow(unused_imports)]
use embedded_can::{Id, StandardId, ExtendedId};
/// All messages
#[derive(Clone, Copy)]
pub enum Messages {
    /// Message1
    Message1(Message1),
    /// Message2
    Message2(Message2),
    /// Message3
    Message3(Message3),
}
impl Messages {
    /// Read message from CAN frame
    #[inline(never)]
    pub fn from_can_message(id: Id, payload: &[u8]) -> Result<Self, CanError> {
        let res = match id {
            Message1::MESSAGE_ID => Messages::Message1(Message1::try_from(payload)?),
            Message2::MESSAGE_ID => Messages::Message2(Message2::try_from(payload)?),
            Message3::MESSAGE_ID => Messages::Message3(Message3::try_from(payload)?),
            id => return Err(CanError::UnknownMessageId(id)),
        };
        Ok(res)
    }
}
/// Message1
///
/// - Standard ID: 1024 (0x400)
/// - Size: 8 bytes
/// - Transmitter: TestNode
#[derive(Clone, Copy)]
pub struct Message1 {
    raw: [u8; 8],
}
impl Message1 {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x400).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const SIGNAL1_MIN: f64 = f64::MIN;
    pub const SIGNAL1_MAX: f64 = f64::MAX;
    /// Constructs a new `Message1` message from values.
    pub fn new(signal1: f64) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_signal1(signal1)?;
        Ok(res)
    }
    /// Returns the raw `Message1` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `Signal1`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn signal1(&self) -> f64 {
        f64::from_bits(
            u64::from(self.raw[0]) | (u64::from(self.raw[1]) << 8)
                | (u64::from(self.raw[2]) << 16) | (u64::from(self.raw[3]) << 24)
                | (u64::from(self.raw[4]) << 32) | (u64::from(self.raw[5]) << 40)
                | (u64::from(self.raw[6]) << 48) | (u64::from(self.raw[7]) << 56),
        )
    }
    /// Returns the raw value of `Signal1`.
    ///
    /// - Start bit: 0
    /// - Signal size: 64 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn signal1_raw_val(&self) -> i64 {
        (u64::from(self.raw[0]) | (u64::from(self.raw[1]) << 8)
            | (u64::from(self.raw[2]) << 16) | (u64::from(self.raw[3]) << 24)
            | (u64::from(self.raw[4]) << 32) | (u64::from(self.raw[5]) << 40)
            | (u64::from(self.raw[6]) << 48) | (u64::from(self.raw[7]) << 56))
            .cast_signed()
    }
    /// Sets the raw value of `Signal1`.
    #[inline(always)]
    pub fn set_signal1_raw_val(&mut self, value: i64) {
        let value = u64::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
        self.raw[2] = (value >> 16).to_le_bytes()[0];
        self.raw[3] = (value >> 24).to_le_bytes()[0];
        self.raw[4] = (value >> 32).to_le_bytes()[0];
        self.raw[5] = (value >> 40).to_le_bytes()[0];
        self.raw[6] = (value >> 48).to_le_bytes()[0];
        self.raw[7] = (value >> 56).to_le_bytes()[0];
    }
    /// Sets the value of `Signal1`.
    #[inline(always)]
    pub fn set_signal1(&mut self, value: f64) -> Result<(), CanError> {
        let value = value.to_bits();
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
impl core::convert::TryFrom<&[u8]> for Message1 {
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
impl embedded_can::Frame for Message1 {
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
/// Message2
///
/// - Standard ID: 1025 (0x401)
/// - Size: 8 bytes
/// - Transmitter: TestNode
#[derive(Clone, Copy)]
pub struct Message2 {
    raw: [u8; 8],
}
impl Message2 {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x401).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const SIGNAL2_MIN: f32 = f32::MIN;
    pub const SIGNAL2_MAX: f32 = f32::MAX;
    pub const SIGNAL1_MIN: f32 = f32::MIN;
    pub const SIGNAL1_MAX: f32 = f32::MAX;
    /// Constructs a new `Message2` message from values.
    pub fn new(signal2: f32, signal1: f32) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_signal2(signal2)?;
        res.set_signal1(signal1)?;
        Ok(res)
    }
    /// Returns the raw `Message2` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `Signal2`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn signal2(&self) -> f32 {
        f32::from_bits(
            u32::from(self.raw[4]) | (u32::from(self.raw[5]) << 8)
                | (u32::from(self.raw[6]) << 16) | (u32::from(self.raw[7]) << 24),
        )
    }
    /// Returns the raw value of `Signal2`.
    ///
    /// - Start bit: 32
    /// - Signal size: 32 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn signal2_raw_val(&self) -> i32 {
        (u32::from(self.raw[4]) | (u32::from(self.raw[5]) << 8)
            | (u32::from(self.raw[6]) << 16) | (u32::from(self.raw[7]) << 24))
            .cast_signed()
    }
    /// Sets the raw value of `Signal2`.
    #[inline(always)]
    pub fn set_signal2_raw_val(&mut self, value: i32) {
        let value = u32::from_ne_bytes(value.to_ne_bytes());
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        self.raw[6] = (value >> 16).to_le_bytes()[0];
        self.raw[7] = (value >> 24).to_le_bytes()[0];
    }
    /// Sets the value of `Signal2`.
    #[inline(always)]
    pub fn set_signal2(&mut self, value: f32) -> Result<(), CanError> {
        let value = value.to_bits();
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        self.raw[6] = (value >> 16).to_le_bytes()[0];
        self.raw[7] = (value >> 24).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `Signal1`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn signal1(&self) -> f32 {
        f32::from_bits(
            u32::from(self.raw[0]) | (u32::from(self.raw[1]) << 8)
                | (u32::from(self.raw[2]) << 16) | (u32::from(self.raw[3]) << 24),
        )
    }
    /// Returns the raw value of `Signal1`.
    ///
    /// - Start bit: 0
    /// - Signal size: 32 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn signal1_raw_val(&self) -> i32 {
        (u32::from(self.raw[0]) | (u32::from(self.raw[1]) << 8)
            | (u32::from(self.raw[2]) << 16) | (u32::from(self.raw[3]) << 24))
            .cast_signed()
    }
    /// Sets the raw value of `Signal1`.
    #[inline(always)]
    pub fn set_signal1_raw_val(&mut self, value: i32) {
        let value = u32::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
        self.raw[2] = (value >> 16).to_le_bytes()[0];
        self.raw[3] = (value >> 24).to_le_bytes()[0];
    }
    /// Sets the value of `Signal1`.
    #[inline(always)]
    pub fn set_signal1(&mut self, value: f32) -> Result<(), CanError> {
        let value = value.to_bits();
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
        self.raw[2] = (value >> 16).to_le_bytes()[0];
        self.raw[3] = (value >> 24).to_le_bytes()[0];
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for Message2 {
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
impl embedded_can::Frame for Message2 {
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
/// Message3
///
/// - Standard ID: 1026 (0x402)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct Message3 {
    raw: [u8; 8],
}
impl Message3 {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x402).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const SIGNAL3_MIN: f32 = -0.125_f32;
    pub const SIGNAL3_MAX: f32 = 0.13_f32;
    /// Constructs a new `Message3` message from values.
    pub fn new(signal3: f32) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_signal3(signal3)?;
        Ok(res)
    }
    /// Returns the raw `Message3` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `Signal3`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 0.001
    /// - Offset: -0.125
    #[inline(always)]
    pub fn signal3(&self) -> f32 {
        let signal = self.raw[0];
        let factor = 0.001_f32;
        let offset = -0.125_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `Signal3`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn signal3_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `Signal3`.
    #[inline(always)]
    pub fn set_signal3_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Sets the value of `Signal3`.
    #[inline(always)]
    pub fn set_signal3(&mut self, value: f32) -> Result<(), CanError> {
        let factor = 0.001_f32;
        let offset = -0.125_f32;
        let value = (value - offset) / factor;
        if !(value > -0.5_f32 && value < 255.5_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Message3::MESSAGE_ID,
                signal: Some("Signal3"),
            });
        }
        let value = (value + 0.49999997_f32) as u8;
        self.raw[0] = value;
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for Message3 {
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
impl embedded_can::Frame for Message3 {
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


#[allow(dead_code)]
fn main() {}
