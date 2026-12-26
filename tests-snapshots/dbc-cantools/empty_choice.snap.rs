/// The name of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_NAME: &str = "empty_choice";
/// The version of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_VERSION: &str = "";
#[allow(unused_imports)]
use embedded_can::{Id, StandardId, ExtendedId};
/// All messages
#[derive(Clone, Copy)]
pub enum Messages {
    /// example_message
    ExampleMessage(ExampleMessage),
}
impl Messages {
    /// Read message from CAN frame
    #[inline(never)]
    pub fn from_can_message(id: Id, payload: &[u8]) -> Result<Self, CanError> {
        let res = match id {
            ExampleMessage::MESSAGE_ID => {
                Messages::ExampleMessage(ExampleMessage::try_from(payload)?)
            }
            id => return Err(CanError::UnknownMessageId(id)),
        };
        Ok(res)
    }
}
/// example_message
///
/// - Standard ID: 10 (0xa)
/// - Size: 3 bytes
/// - Transmitter: tx_node
#[derive(Clone, Copy)]
pub struct ExampleMessage {
    raw: [u8; 3],
}
impl ExampleMessage {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(StandardId::new(0xa).unwrap());
    pub const MESSAGE_SIZE: usize = 3;
    pub const NO_CHOICE_MIN: i8 = 0_i8;
    pub const NO_CHOICE_MAX: i8 = 0_i8;
    pub const EMPTY_CHOICE_MIN: i8 = 0_i8;
    pub const EMPTY_CHOICE_MAX: i8 = 0_i8;
    pub const NON_EMPTY_CHOICE_MIN: i8 = 0_i8;
    pub const NON_EMPTY_CHOICE_MAX: i8 = 0_i8;
    /// Constructs a new `example_message` message from values.
    pub fn new(
        no_choice: i8,
        empty_choice: ExampleMessageEmptyChoice,
        non_empty_choice: ExampleMessageNonEmptyChoice,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 3] };
        res.set_no_choice(no_choice)?;
        res.set_empty_choice(empty_choice)?;
        res.set_non_empty_choice(non_empty_choice)?;
        Ok(res)
    }
    /// Returns the raw `example_message` message payload.
    pub fn raw(&self) -> &[u8; 3] {
        &self.raw
    }
    /// Returns the value of `no_choice`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn no_choice(&self) -> i8 {
        self.no_choice_raw_val()
    }
    /// Returns the raw value of `no_choice`.
    ///
    /// - Start bit: 16
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn no_choice_raw_val(&self) -> i8 {
        self.raw[2].cast_signed()
    }
    /// Sets the raw value of `no_choice`.
    #[inline(always)]
    pub fn set_no_choice_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[2] = value;
    }
    /// Sets the value of `no_choice`.
    #[inline(always)]
    pub fn set_no_choice(&mut self, value: i8) -> Result<(), CanError> {
        if !(0_i8..=0_i8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: ExampleMessage::MESSAGE_ID,
            });
        }
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[2] = value;
        Ok(())
    }
    /// Returns the value of `empty_choice`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn empty_choice(&self) -> ExampleMessageEmptyChoice {
        match self.empty_choice_raw_val() {
            _ => ExampleMessageEmptyChoice::_Other(self.empty_choice_phys_val()),
        }
    }
    #[inline(always)]
    fn empty_choice_phys_val(&self) -> i8 {
        self.empty_choice_raw_val()
    }
    /// Returns the raw value of `empty_choice`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn empty_choice_raw_val(&self) -> i8 {
        self.raw[1].cast_signed()
    }
    /// Sets the raw value of `empty_choice`.
    #[inline(always)]
    pub fn set_empty_choice_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[1] = value;
    }
    /// Sets the value of `empty_choice`.
    #[inline(always)]
    pub fn set_empty_choice(
        &mut self,
        value: ExampleMessageEmptyChoice,
    ) -> Result<(), CanError> {
        match value {
            ExampleMessageEmptyChoice::_Other(v) => self.set_empty_choice_phys_val(v)?,
        }
        Ok(())
    }
    #[inline(always)]
    fn set_empty_choice_phys_val(&mut self, value: i8) -> Result<(), CanError> {
        if !(0_i8..=0_i8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: ExampleMessage::MESSAGE_ID,
            });
        }
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[1] = value;
        Ok(())
    }
    /// Returns the value of `non_empty_choice`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn non_empty_choice(&self) -> ExampleMessageNonEmptyChoice {
        match self.non_empty_choice_raw_val() {
            -1 => ExampleMessageNonEmptyChoice::NotAvailable,
            -2 => ExampleMessageNonEmptyChoice::Error,
            _ => ExampleMessageNonEmptyChoice::_Other(self.non_empty_choice_phys_val()),
        }
    }
    #[inline(always)]
    fn non_empty_choice_phys_val(&self) -> i8 {
        self.non_empty_choice_raw_val()
    }
    /// Returns the raw value of `non_empty_choice`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn non_empty_choice_raw_val(&self) -> i8 {
        self.raw[0].cast_signed()
    }
    /// Sets the raw value of `non_empty_choice`.
    #[inline(always)]
    pub fn set_non_empty_choice_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value;
    }
    /// Sets the value of `non_empty_choice`.
    #[inline(always)]
    pub fn set_non_empty_choice(
        &mut self,
        value: ExampleMessageNonEmptyChoice,
    ) -> Result<(), CanError> {
        match value {
            ExampleMessageNonEmptyChoice::NotAvailable => {
                self.set_non_empty_choice_raw_val(-1)
            }
            ExampleMessageNonEmptyChoice::Error => self.set_non_empty_choice_raw_val(-2),
            ExampleMessageNonEmptyChoice::_Other(v) => {
                self.set_non_empty_choice_phys_val(v)?
            }
        }
        Ok(())
    }
    #[inline(always)]
    fn set_non_empty_choice_phys_val(&mut self, value: i8) -> Result<(), CanError> {
        if !(0_i8..=0_i8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: ExampleMessage::MESSAGE_ID,
            });
        }
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value;
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for ExampleMessage {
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
impl embedded_can::Frame for ExampleMessage {
    fn new(id: impl Into<Id>, data: &[u8]) -> Option<Self> {
        if id.into() != Self::MESSAGE_ID { None } else { data.try_into().ok() }
    }
    fn new_remote(_id: impl Into<Id>, _dlc: usize) -> Option<Self> {
        unimplemented!()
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
/// Defined values for empty_choice
#[derive(Clone, Copy, PartialEq)]
pub enum ExampleMessageEmptyChoice {
    /// The physical value, if the raw value has no description.
    _Other(i8),
}
impl From<ExampleMessageEmptyChoice> for i8 {
    fn from(val: ExampleMessageEmptyChoice) -> i8 {
        match val {
            ExampleMessageEmptyChoice::_Other(x) => x,
        }
    }
}
/// Defined values for non_empty_choice
#[derive(Clone, Copy, PartialEq)]
pub enum ExampleMessageNonEmptyChoice {
    NotAvailable,
    Error,
    /// The physical value, if the raw value has no description.
    _Other(i8),
}
impl From<ExampleMessageNonEmptyChoice> for i8 {
    fn from(val: ExampleMessageNonEmptyChoice) -> i8 {
        match val {
            ExampleMessageNonEmptyChoice::NotAvailable => -1,
            ExampleMessageNonEmptyChoice::Error => -2,
            ExampleMessageNonEmptyChoice::_Other(x) => x,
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
