/// The name of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_NAME: &str = "mod_name_len_dest";
/// The version of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_VERSION: &str = "";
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
    /// msg_now_short
    MsgNowShort(MsgNowShort),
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
            MsgNowShort::MESSAGE_ID => {
                Messages::MsgNowShort(MsgNowShort::try_from(payload)?)
            }
            id => return Err(CanError::UnknownMessageId(id)),
        };
        Ok(res)
    }
}
/// msg_now_short
///
/// - Standard ID: 1 (0x1)
/// - Size: 8 bytes
/// - Transmitter: node_now_short
#[allow(clippy::pedantic)]
#[derive(Clone, Copy)]
pub struct MsgNowShort {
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
impl MsgNowShort {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(StandardId::new(0x1).unwrap());
    pub const MESSAGE_SIZE: usize = 8;
    pub const SIG_NOW_SHORT_MIN: u8 = 0_u8;
    pub const SIG_NOW_SHORT_MAX: u8 = 0_u8;
    /// Constructs a new `msg_now_short` message from values.
    pub fn new(sig_now_short: u8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_sig_now_short(sig_now_short)?;
        Ok(res)
    }
    /// Returns the raw `msg_now_short` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `sig_now_short`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn sig_now_short(&self) -> u8 {
        self.sig_now_short_raw_val()
    }
    /// Returns the raw value of `sig_now_short`.
    ///
    /// - Start bit: 1
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sig_now_short_raw_val(&self) -> u8 {
        (self.raw[0] >> 1) | ((self.raw[1] & 0x01) << 7)
    }
    /// Sets the raw value of `sig_now_short`.
    #[inline(always)]
    pub fn set_sig_now_short_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0x01) | ((value << 1) & 0xfe);
        self.raw[1] = (self.raw[1] & 0xfe) | ((value >> 7) & 0x01);
    }
    /// Sets the value of `sig_now_short`.
    #[inline(always)]
    pub fn set_sig_now_short(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: MsgNowShort::MESSAGE_ID,
            });
        }
        self.raw[0] = (self.raw[0] & 0x01) | ((value << 1) & 0xfe);
        self.raw[1] = (self.raw[1] & 0xfe) | ((value >> 7) & 0x01);
        Ok(())
    }
}
#[allow(clippy::pedantic)]
impl core::convert::TryFrom<&[u8]> for MsgNowShort {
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
impl embedded_can::Frame for MsgNowShort {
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
