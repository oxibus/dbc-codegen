/// The name of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_NAME: &str = "dump_signal_choices";
/// The version of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_VERSION: &str = "HIPBNYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYYY/4/%%%/4/'%**4YYY///";
#[allow(unused_imports)]
use embedded_can::{Id, StandardId, ExtendedId};
/// All messages
#[derive(Clone, Copy)]
pub enum Messages {
    /// Message0
    Message0(Message0),
}
impl Messages {
    /// Read message from CAN frame
    #[inline(never)]
    pub fn from_can_message(id: Id, payload: &[u8]) -> Result<Self, CanError> {
        let res = match id {
            Message0::MESSAGE_ID => Messages::Message0(Message0::try_from(payload)?),
            id => return Err(CanError::UnknownMessageId(id)),
        };
        Ok(res)
    }
}
/// Message0
///
/// - Standard ID: 1024 (0x400)
/// - Size: 8 bytes
/// - Transmitter: Node0
#[derive(Clone, Copy)]
pub struct Message0 {
    raw: [u8; 8],
}
impl Message0 {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x400).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const FOO_SIGNAL_MIN: u8 = 0_u8;
    pub const FOO_SIGNAL_MAX: u8 = 3_u8;
    pub const BAR_SIGNAL_MIN: u8 = 0_u8;
    pub const BAR_SIGNAL_MAX: u8 = 7_u8;
    /// Constructs a new `Message0` message from values.
    pub fn new(
        foo_signal: Message0FooSignal,
        bar_signal: Message0BarSignal,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_foo_signal(foo_signal)?;
        res.set_bar_signal(bar_signal)?;
        Ok(res)
    }
    /// Returns the raw `Message0` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `FooSignal`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn foo_signal(&self) -> Message0FooSignal {
        match self.foo_signal_raw_val() {
            0 => Message0FooSignal::FooA,
            1 => Message0FooSignal::FooB,
            2 => Message0FooSignal::FooC,
            3 => Message0FooSignal::FooD,
            _ => Message0FooSignal::Other(self.foo_signal_phys_val()),
        }
    }
    /// Returns the physical value of `FooSignal`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn foo_signal_phys_val(&self) -> u8 {
        self.foo_signal_raw_val()
    }
    /// Returns the raw value of `FooSignal`.
    ///
    /// - Start bit: 0
    /// - Signal size: 2 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn foo_signal_raw_val(&self) -> u8 {
        self.raw[0] & 0x03
    }
    /// Sets the raw value of `FooSignal`.
    #[inline(always)]
    pub fn set_foo_signal_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0xfc) | (value & 0x03);
    }
    /// Sets the value of `FooSignal`.
    #[inline(always)]
    pub fn set_foo_signal(&mut self, value: Message0FooSignal) -> Result<(), CanError> {
        match value {
            Message0FooSignal::FooA => self.set_foo_signal_raw_val(0),
            Message0FooSignal::FooB => self.set_foo_signal_raw_val(1),
            Message0FooSignal::FooC => self.set_foo_signal_raw_val(2),
            Message0FooSignal::FooD => self.set_foo_signal_raw_val(3),
            Message0FooSignal::Other(v) => self.set_foo_signal_phys_val(v)?,
        }
        Ok(())
    }
    /// Sets the physical value of `FooSignal`.
    #[inline(always)]
    pub fn set_foo_signal_phys_val(&mut self, value: u8) -> Result<(), CanError> {
        if !(0..=3).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Message0::MESSAGE_ID,
                signal: "FooSignal",
            });
        }
        self.raw[0] = (self.raw[0] & 0xfc) | (value & 0x03);
        Ok(())
    }
    /// Returns the value of `BarSignal`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn bar_signal(&self) -> Message0BarSignal {
        match self.bar_signal_raw_val() {
            0 => Message0BarSignal::BarA,
            1 => Message0BarSignal::BarB,
            2 => Message0BarSignal::BarC,
            3 => Message0BarSignal::BarD,
            4 => Message0BarSignal::BarE,
            5 => Message0BarSignal::BarF,
            6 => Message0BarSignal::BarG,
            7 => Message0BarSignal::BarH,
            _ => Message0BarSignal::Other(self.bar_signal_phys_val()),
        }
    }
    /// Returns the physical value of `BarSignal`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bar_signal_phys_val(&self) -> u8 {
        self.bar_signal_raw_val()
    }
    /// Returns the raw value of `BarSignal`.
    ///
    /// - Start bit: 2
    /// - Signal size: 3 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bar_signal_raw_val(&self) -> u8 {
        (self.raw[0] >> 2) & 0x07
    }
    /// Sets the raw value of `BarSignal`.
    #[inline(always)]
    pub fn set_bar_signal_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0xe3) | ((value << 2) & 0x1c);
    }
    /// Sets the value of `BarSignal`.
    #[inline(always)]
    pub fn set_bar_signal(&mut self, value: Message0BarSignal) -> Result<(), CanError> {
        match value {
            Message0BarSignal::BarA => self.set_bar_signal_raw_val(0),
            Message0BarSignal::BarB => self.set_bar_signal_raw_val(1),
            Message0BarSignal::BarC => self.set_bar_signal_raw_val(2),
            Message0BarSignal::BarD => self.set_bar_signal_raw_val(3),
            Message0BarSignal::BarE => self.set_bar_signal_raw_val(4),
            Message0BarSignal::BarF => self.set_bar_signal_raw_val(5),
            Message0BarSignal::BarG => self.set_bar_signal_raw_val(6),
            Message0BarSignal::BarH => self.set_bar_signal_raw_val(7),
            Message0BarSignal::Other(v) => self.set_bar_signal_phys_val(v)?,
        }
        Ok(())
    }
    /// Sets the physical value of `BarSignal`.
    #[inline(always)]
    pub fn set_bar_signal_phys_val(&mut self, value: u8) -> Result<(), CanError> {
        if !(0..=7).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Message0::MESSAGE_ID,
                signal: "BarSignal",
            });
        }
        self.raw[0] = (self.raw[0] & 0xe3) | ((value << 2) & 0x1c);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for Message0 {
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
impl embedded_can::Frame for Message0 {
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
/// Defined values for FooSignal
#[derive(Clone, Copy, PartialEq)]
pub enum Message0FooSignal {
    FooA,
    FooB,
    FooC,
    FooD,
    /// The physical value, if the raw value has no description.
    Other(u8),
}
impl From<Message0FooSignal> for u8 {
    fn from(val: Message0FooSignal) -> u8 {
        match val {
            Message0FooSignal::FooA => 0,
            Message0FooSignal::FooB => 1,
            Message0FooSignal::FooC => 2,
            Message0FooSignal::FooD => 3,
            Message0FooSignal::Other(x) => x,
        }
    }
}
/// Defined values for BarSignal
#[derive(Clone, Copy, PartialEq)]
pub enum Message0BarSignal {
    BarA,
    BarB,
    BarC,
    BarD,
    BarE,
    BarF,
    BarG,
    BarH,
    /// The physical value, if the raw value has no description.
    Other(u8),
}
impl From<Message0BarSignal> for u8 {
    fn from(val: Message0BarSignal) -> u8 {
        match val {
            Message0BarSignal::BarA => 0,
            Message0BarSignal::BarB => 1,
            Message0BarSignal::BarC => 2,
            Message0BarSignal::BarD => 3,
            Message0BarSignal::BarE => 4,
            Message0BarSignal::BarF => 5,
            Message0BarSignal::BarG => 6,
            Message0BarSignal::BarH => 7,
            Message0BarSignal::Other(x) => x,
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
        /// dbc signal name, with a number if it was renamed to avoid a name clash
        signal: &'static str,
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
