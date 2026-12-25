/// The name of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_NAME: &str = "mod_name_len_src";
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
    /// Msg_will_be_shortened_3456789_12
    MsgWillBeShortened345678912(MsgWillBeShortened345678912),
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
            MsgWillBeShortened345678912::MESSAGE_ID => {
                Messages::MsgWillBeShortened345678912(
                    MsgWillBeShortened345678912::try_from(payload)?,
                )
            }
            id => return Err(CanError::UnknownMessageId(id)),
        };
        Ok(res)
    }
}
/// Msg_will_be_shortened_3456789_12
///
/// - Standard ID: 1 (0x1)
/// - Size: 8 bytes
/// - Transmitter: Node_will_be_shortened_456789_12
#[allow(clippy::pedantic)]
#[derive(Clone, Copy)]
pub struct MsgWillBeShortened345678912 {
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
impl MsgWillBeShortened345678912 {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(StandardId::new(0x1).unwrap());
    pub const MESSAGE_SIZE: usize = 8;
    pub const SIG_WILL_BE_SHORTENED_3456789_12_MIN: u8 = 0_u8;
    pub const SIG_WILL_BE_SHORTENED_3456789_12_MAX: u8 = 0_u8;
    /// Constructs a new `Msg_will_be_shortened_3456789_12` message from values.
    pub fn new(sig_will_be_shortened_3456789_12: u8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_sig_will_be_shortened_3456789_12(sig_will_be_shortened_3456789_12)?;
        Ok(res)
    }
    /// Returns the raw `Msg_will_be_shortened_3456789_12` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `Sig_will_be_shortened_3456789_12`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn sig_will_be_shortened_3456789_12(&self) -> u8 {
        self.sig_will_be_shortened_3456789_12_raw_val()
    }
    /// Returns the raw value of `Sig_will_be_shortened_3456789_12`.
    ///
    /// - Start bit: 1
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn sig_will_be_shortened_3456789_12_raw_val(&self) -> u8 {
        (self.raw[0] >> 1) | ((self.raw[1] & 0x01) << 7)
    }
    /// Sets the raw value of `Sig_will_be_shortened_3456789_12`.
    #[inline(always)]
    pub fn set_sig_will_be_shortened_3456789_12_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0x01) | ((value << 1) & 0xfe);
        self.raw[1] = (self.raw[1] & 0xfe) | ((value >> 7) & 0x01);
    }
    /// Sets the value of `Sig_will_be_shortened_3456789_12`.
    #[inline(always)]
    pub fn set_sig_will_be_shortened_3456789_12(
        &mut self,
        value: u8,
    ) -> Result<(), CanError> {
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: MsgWillBeShortened345678912::MESSAGE_ID,
            });
        }
        self.raw[0] = (self.raw[0] & 0x01) | ((value << 1) & 0xfe);
        self.raw[1] = (self.raw[1] & 0xfe) | ((value >> 7) & 0x01);
        Ok(())
    }
}
#[allow(clippy::pedantic)]
impl core::convert::TryFrom<&[u8]> for MsgWillBeShortened345678912 {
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
impl embedded_can::Frame for MsgWillBeShortened345678912 {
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
