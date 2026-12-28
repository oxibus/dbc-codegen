/// The name of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_NAME: &str = "val_table";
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
}
impl Messages {
    /// Read message from CAN frame
    #[inline(never)]
    pub fn from_can_message(id: Id, payload: &[u8]) -> Result<Self, CanError> {
        let res = match id {
            Message1::MESSAGE_ID => Messages::Message1(Message1::try_from(payload)?),
            id => return Err(CanError::UnknownMessageId(id)),
        };
        Ok(res)
    }
}
/// Message1
///
/// - Standard ID: 0 (0x0)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct Message1 {
    raw: [u8; 8],
}
impl Message1 {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(StandardId::new(0x0).unwrap());
    pub const MESSAGE_SIZE: usize = 8;
    pub const SIGNAL1_MIN: i8 = -128_i8;
    pub const SIGNAL1_MAX: i8 = 127_i8;
    /// Constructs a new `Message1` message from values.
    pub fn new(signal1: Message1Signal1) -> Result<Self, CanError> {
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
    #[inline(always)]
    pub fn signal1(&self) -> Message1Signal1 {
        match self.signal1_raw_val() {
            1 => Message1Signal1::One,
            0 => Message1Signal1::Zero,
            _ => Message1Signal1::Other(self.signal1_phys_val()),
        }
    }
    /// Returns the physical value of `Signal1`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn signal1_phys_val(&self) -> i8 {
        self.signal1_raw_val()
    }
    /// Returns the raw value of `Signal1`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn signal1_raw_val(&self) -> i8 {
        self.raw[0].cast_signed()
    }
    /// Sets the raw value of `Signal1`.
    #[inline(always)]
    pub fn set_signal1_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value;
    }
    /// Sets the value of `Signal1`.
    #[inline(always)]
    pub fn set_signal1(&mut self, value: Message1Signal1) -> Result<(), CanError> {
        let value = match value {
            Message1Signal1::One => 1,
            Message1Signal1::Zero => 0,
            Message1Signal1::Other(v) => return self.set_signal1_phys_val(v),
        };
        self.set_signal1_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `Signal1`.
    #[inline(always)]
    pub fn set_signal1_phys_val(&mut self, value: i8) -> Result<(), CanError> {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value;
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
/// Defined values for Signal1
#[derive(Clone, Copy, PartialEq)]
pub enum Message1Signal1 {
    One,
    Zero,
    /// The physical value, if the raw value has no description.
    Other(i8),
}
impl From<Message1Signal1> for i8 {
    fn from(val: Message1Signal1) -> i8 {
        match val {
            Message1Signal1::One => 1,
            Message1Signal1::Zero => 0,
            Message1Signal1::Other(x) => x,
        }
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
