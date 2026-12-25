/// The name of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_NAME: &str = "no_signals";
/// The version of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_VERSION: &str = "HIPBNYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYY/4/%%%/4/'%**4YYY///";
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
    /// Message1
    Message1(Message1),
    /// Message2
    Message2(Message2),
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
            Message1::MESSAGE_ID => Messages::Message1(Message1::try_from(payload)?),
            Message2::MESSAGE_ID => Messages::Message2(Message2::try_from(payload)?),
            id => return Err(CanError::UnknownMessageId(id)),
        };
        Ok(res)
    }
}
/// Message1
///
/// - Standard ID: 1024 (0x400)
/// - Size: 5 bytes
/// - Transmitter: TestNode
#[allow(clippy::pedantic)]
#[derive(Clone, Copy)]
pub struct Message1 {
    raw: [u8; 5],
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
impl Message1 {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x400).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 5;
    /// Constructs a new `Message1` message from values.
    pub fn new() -> Result<Self, CanError> {
        let res = Self { raw: [0x00; 5] };
        Ok(res)
    }
    /// Returns the raw `Message1` message payload.
    pub fn raw(&self) -> &[u8; 5] {
        &self.raw
    }
}
#[allow(clippy::pedantic)]
impl core::convert::TryFrom<&[u8]> for Message1 {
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
#[allow(clippy::pedantic)]
impl embedded_can::Frame for Message1 {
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
/// Message2
///
/// - Standard ID: 1025 (0x401)
/// - Size: 0 bytes
/// - Transmitter: TestNode
#[allow(clippy::pedantic)]
#[derive(Clone, Copy)]
pub struct Message2 {
    raw: [u8; 0],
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
impl Message2 {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x401).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 0;
    /// Constructs a new `Message2` message from values.
    pub fn new() -> Result<Self, CanError> {
        let res = Self { raw: [0x00; 0] };
        Ok(res)
    }
    /// Returns the raw `Message2` message payload.
    pub fn raw(&self) -> &[u8; 0] {
        &self.raw
    }
}
#[allow(clippy::pedantic)]
impl core::convert::TryFrom<&[u8]> for Message2 {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 0 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 0];
        raw.copy_from_slice(&payload[..0]);
        Ok(Self { raw })
    }
}
#[allow(clippy::pedantic)]
impl embedded_can::Frame for Message2 {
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
