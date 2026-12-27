/// The name of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_NAME: &str = "motohawk_with_comments";
/// The version of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_VERSION: &str = "1.0";
#[allow(unused_imports)]
use embedded_can::{Id, StandardId, ExtendedId};
/// All messages
#[derive(Clone, Copy)]
pub enum Messages {
    /// ExampleMessage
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
/// ExampleMessage
///
/// - Standard ID: 496 (0x1f0)
/// - Size: 8 bytes
/// - Transmitter: PCM1
///
/// Example message used as template in MotoHawk models.
#[derive(Clone, Copy)]
pub struct ExampleMessage {
    raw: [u8; 8],
}
impl ExampleMessage {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x1f0).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const TEMPERATURE_MIN: f32 = 229.52_f32;
    pub const TEMPERATURE_MAX: f32 = 270.47_f32;
    pub const AVERAGE_RADIUS_MIN: f32 = 0_f32;
    pub const AVERAGE_RADIUS_MAX: f32 = 5_f32;
    /// Constructs a new `ExampleMessage` message from values.
    pub fn new(
        temperature: f32,
        average_radius: f32,
        enable: ExampleMessageEnable,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_temperature(temperature)?;
        res.set_average_radius(average_radius)?;
        res.set_enable(enable)?;
        Ok(res)
    }
    /// Returns the raw `ExampleMessage` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `Temperature`.
    ///
    /// Temperature with a really long and complicated comment that probably require many many lines in a decently wide terminal
    ///
    /// - Min: 229.52
    /// - Max: 270.47
    /// - Unit: "degK"
    /// - Receivers: PCM1, FOO
    /// - Factor: 0.01
    /// - Offset: 250
    #[inline(always)]
    pub fn temperature(&self) -> f32 {
        let signal = (((u16::from(self.raw[0] & 0x01) << 11)
            | (u16::from(self.raw[1]) << 3) | u16::from(self.raw[2] >> 5))
            .cast_signed() << 4) >> 4;
        let factor = 0.01_f32;
        let offset = 250_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `Temperature`.
    ///
    /// - Start bit: 0
    /// - Signal size: 12 bits
    /// - Byte order: BigEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn temperature_raw_val(&self) -> i16 {
        (((u16::from(self.raw[0] & 0x01) << 11) | (u16::from(self.raw[1]) << 3)
            | u16::from(self.raw[2] >> 5))
            .cast_signed() << 4) >> 4
    }
    /// Sets the raw value of `Temperature`.
    #[inline(always)]
    pub fn set_temperature_raw_val(&mut self, value: i16) {
        let value = u16::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = (self.raw[0] & 0xfe) | ((value >> 11).to_le_bytes()[0] & 0x01);
        self.raw[1] = (value >> 3).to_le_bytes()[0];
        self.raw[2] = (self.raw[2] & 0x1f) | ((value.to_le_bytes()[0] << 5) & 0xe0);
    }
    /// Sets the value of `Temperature`.
    #[inline(always)]
    pub fn set_temperature(&mut self, value: f32) -> Result<(), CanError> {
        if !(229.52_f32..=270.47_f32).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: ExampleMessage::MESSAGE_ID,
                signal: Some("Temperature"),
            });
        }
        let factor = 0.01_f32;
        let offset = 250_f32;
        let value = (value - offset) / factor;
        if !(value > -2048.5_f32 && value < 2047.5_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: ExampleMessage::MESSAGE_ID,
                signal: Some("Temperature"),
            });
        }
        let value = (value + 0.49999997_f32.copysign(value)) as i16;
        let value = value.clamp(-2048, 2047);
        let value = u16::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = (self.raw[0] & 0xfe) | ((value >> 11).to_le_bytes()[0] & 0x01);
        self.raw[1] = (value >> 3).to_le_bytes()[0];
        self.raw[2] = (self.raw[2] & 0x1f) | ((value.to_le_bytes()[0] << 5) & 0xe0);
        Ok(())
    }
    /// Returns the value of `AverageRadius`.
    ///
    /// AverageRadius signal comment
    ///
    /// - Min: 0
    /// - Max: 5
    /// - Unit: "m"
    /// - Receivers: Vector__XXX
    /// - Factor: 0.1
    /// - Offset: 0
    #[inline(always)]
    pub fn average_radius(&self) -> f32 {
        let signal = (self.raw[0] >> 1) & 0x3f;
        let factor = 0.1_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `AverageRadius`.
    ///
    /// - Start bit: 6
    /// - Signal size: 6 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn average_radius_raw_val(&self) -> u8 {
        (self.raw[0] >> 1) & 0x3f
    }
    /// Sets the raw value of `AverageRadius`.
    #[inline(always)]
    pub fn set_average_radius_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0x81) | ((value << 1) & 0x7e);
    }
    /// Sets the value of `AverageRadius`.
    #[inline(always)]
    pub fn set_average_radius(&mut self, value: f32) -> Result<(), CanError> {
        if !(0_f32..=5_f32).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: ExampleMessage::MESSAGE_ID,
                signal: Some("AverageRadius"),
            });
        }
        let factor = 0.1_f32;
        let offset = 0_f32;
        let value = (value - offset) / factor;
        if !(value > -0.5_f32 && value < 63.5_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: ExampleMessage::MESSAGE_ID,
                signal: Some("AverageRadius"),
            });
        }
        let value = (value + 0.49999997_f32) as u8;
        let value = value.clamp(0, 63);
        self.raw[0] = (self.raw[0] & 0x81) | ((value << 1) & 0x7e);
        Ok(())
    }
    /// Returns the value of `Enable`.
    ///
    /// Enable signal comment
    ///
    /// - Min/Max: Not specified
    /// - Unit: "-"
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn enable(&self) -> ExampleMessageEnable {
        match self.enable_raw_val() {
            0 => ExampleMessageEnable::Disabled,
            1 => ExampleMessageEnable::Enabled,
            _ => ExampleMessageEnable::Other(self.enable_phys_val()),
        }
    }
    /// Returns the physical value of `Enable`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn enable_phys_val(&self) -> bool {
        self.enable_raw_val() == 1
    }
    /// Returns the raw value of `Enable`.
    ///
    /// - Start bit: 7
    /// - Signal size: 1 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn enable_raw_val(&self) -> u8 {
        self.raw[0] >> 7
    }
    /// Sets the raw value of `Enable`.
    #[inline(always)]
    pub fn set_enable_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0x7f) | ((value << 7) & 0x80);
    }
    /// Sets the value of `Enable`.
    #[inline(always)]
    pub fn set_enable(&mut self, value: ExampleMessageEnable) -> Result<(), CanError> {
        let value = match value {
            ExampleMessageEnable::Disabled => 0,
            ExampleMessageEnable::Enabled => 1,
            ExampleMessageEnable::Other(v) => return self.set_enable_phys_val(v),
        };
        self.set_enable_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `Enable`.
    #[inline(always)]
    pub fn set_enable_phys_val(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[0] = (self.raw[0] & 0x7f) | ((value << 7) & 0x80);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for ExampleMessage {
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
impl embedded_can::Frame for ExampleMessage {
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
/// Defined values for Enable
#[derive(Clone, Copy, PartialEq)]
pub enum ExampleMessageEnable {
    Disabled,
    Enabled,
    /// The physical value, if the raw value has no description.
    Other(bool),
}
impl From<ExampleMessageEnable> for bool {
    fn from(val: ExampleMessageEnable) -> bool {
        match val {
            ExampleMessageEnable::Disabled => false,
            ExampleMessageEnable::Enabled => true,
            ExampleMessageEnable::Other(x) => x,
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
