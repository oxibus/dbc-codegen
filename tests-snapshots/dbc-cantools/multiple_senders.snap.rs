/// The name of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_NAME: &str = "multiple_senders";
/// The version of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_VERSION: &str = "";
#[allow(unused_imports)]
use embedded_can::{Id, StandardId, ExtendedId};
/// All messages
#[derive(Clone, Copy)]
pub enum Messages {
    /// Bar
    Bar(Bar),
}
impl Messages {
    /// Read message from CAN frame
    #[inline(never)]
    pub fn from_can_message(id: Id, payload: &[u8]) -> Result<Self, CanError> {
        let res = match id {
            Bar::MESSAGE_ID => Messages::Bar(Bar::try_from(payload)?),
            id => return Err(CanError::UnknownMessageId(id)),
        };
        Ok(res)
    }
}
/// Bar
///
/// - Standard ID: 1 (0x1)
/// - Size: 4 bytes
/// - Transmitter: FOO
#[derive(Clone, Copy)]
pub struct Bar {
    raw: [u8; 4],
}
impl Bar {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(StandardId::new(0x1).unwrap());
    pub const MESSAGE_SIZE: usize = 4;
    pub const BINARY32_MIN: i32 = -2147483648_i32;
    pub const BINARY32_MAX: i32 = 2147483647_i32;
    /// Constructs a new `Bar` message from values.
    pub fn new(binary32: i32) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 4] };
        res.set_binary32(binary32)?;
        Ok(res)
    }
    /// Returns the raw `Bar` message payload.
    pub fn raw(&self) -> &[u8; 4] {
        &self.raw
    }
    /// Returns the value of `Binary32`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: FUM
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn binary32(&self) -> i32 {
        self.binary32_raw_val()
    }
    /// Returns the raw value of `Binary32`.
    ///
    /// - Start bit: 0
    /// - Signal size: 32 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn binary32_raw_val(&self) -> i32 {
        (u32::from(self.raw[0]) | (u32::from(self.raw[1]) << 8)
            | (u32::from(self.raw[2]) << 16) | (u32::from(self.raw[3]) << 24))
            .cast_signed()
    }
    /// Sets the raw value of `Binary32`.
    #[inline(always)]
    pub fn set_binary32_raw_val(&mut self, value: i32) {
        let value = u32::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
        self.raw[2] = (value >> 16).to_le_bytes()[0];
        self.raw[3] = (value >> 24).to_le_bytes()[0];
    }
    /// Sets the value of `Binary32`.
    #[inline(always)]
    pub fn set_binary32(&mut self, value: i32) -> Result<(), CanError> {
        let value = u32::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
        self.raw[2] = (value >> 16).to_le_bytes()[0];
        self.raw[3] = (value >> 24).to_le_bytes()[0];
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for Bar {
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
