/// The name of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_NAME: &str = "BU_BO_REL_";
/// The version of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_VERSION: &str = "";
#[allow(unused_imports)]
use embedded_can::{Id, StandardId, ExtendedId};
/// All messages
#[derive(Clone, Copy)]
pub enum Messages {
    /// CONTROL
    Control(Control),
}
impl Messages {
    /// Read message from CAN frame
    #[inline(never)]
    pub fn from_can_message(id: Id, payload: &[u8]) -> Result<Self, CanError> {
        let res = match id {
            Control::MESSAGE_ID => Messages::Control(Control::try_from(payload)?),
            id => return Err(CanError::UnknownMessageId(id)),
        };
        Ok(res)
    }
}
/// CONTROL
///
/// - Standard ID: 1 (0x1)
/// - Size: 7 bytes
/// - Transmitter: COM
#[derive(Clone, Copy)]
pub struct Control {
    raw: [u8; 7],
}
impl Control {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(StandardId::new(0x1).unwrap());
    pub const MESSAGE_SIZE: usize = 7;
    pub const STATE_MIN: u8 = 0_u8;
    pub const STATE_MAX: u8 = 100_u8;
    /// Constructs a new `CONTROL` message from values.
    pub fn new(state: ControlState) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 7] };
        res.set_state(state)?;
        Ok(res)
    }
    /// Returns the raw `CONTROL` message payload.
    pub fn raw(&self) -> &[u8; 7] {
        &self.raw
    }
    /// Returns the value of `state`.
    ///
    /// - Min: 0
    /// - Max: 100
    /// - Unit: "%"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn state(&self) -> ControlState {
        match self.state_raw_val() {
            255 => ControlState::Invalid,
            _ => ControlState::Other(self.state_phys_val()),
        }
    }
    /// Returns the physical value of `state`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn state_phys_val(&self) -> u8 {
        self.state_raw_val()
    }
    /// Returns the raw value of `state`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn state_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `state`.
    #[inline(always)]
    pub fn set_state_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Sets the value of `state`.
    #[inline(always)]
    pub fn set_state(&mut self, value: ControlState) -> Result<(), CanError> {
        let value = match value {
            ControlState::Invalid => 255,
            ControlState::Other(v) => return self.set_state_phys_val(v),
        };
        self.set_state_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `state`.
    #[inline(always)]
    pub fn set_state_phys_val(&mut self, value: u8) -> Result<(), CanError> {
        if !(0_u8..=100_u8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Control::MESSAGE_ID,
                signal: Some("state"),
            });
        }
        self.raw[0] = value;
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for Control {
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
impl embedded_can::Frame for Control {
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
/// Defined values for state
#[derive(Clone, Copy, PartialEq)]
pub enum ControlState {
    Invalid,
    /// The physical value, if the raw value has no description.
    Other(u8),
}
impl From<ControlState> for u8 {
    fn from(val: ControlState) -> u8 {
        match val {
            ControlState::Invalid => 255,
            ControlState::Other(x) => x,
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
