/// The name of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_NAME: &str = "issue_636_negative_scaling";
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
/// - Size: 2 bytes
/// - Transmitter: PCM1
///
/// Example message
#[derive(Clone, Copy)]
pub struct ExampleMessage {
    raw: [u8; 2],
}
impl ExampleMessage {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x1f0).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 2;
    pub const TEMPERATURE_MIN: f32 = 4070_f32;
    pub const TEMPERATURE_MAX: f32 = 4100_f32;
    /// Constructs a new `ExampleMessage` message from values.
    pub fn new(temperature: ExampleMessageTemperature) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 2] };
        res.set_temperature(temperature)?;
        Ok(res)
    }
    /// Returns the raw `ExampleMessage` message payload.
    pub fn raw(&self) -> &[u8; 2] {
        &self.raw
    }
    /// Returns the value of `Temperature`.
    ///
    /// - Min: 4070
    /// - Max: 4100
    /// - Unit: "degK"
    /// - Receivers: PCM1, FOO
    #[inline(always)]
    pub fn temperature(&self) -> ExampleMessageTemperature {
        match self.temperature_raw_val() {
            4095 => ExampleMessageTemperature::Error,
            4094 => ExampleMessageTemperature::Init,
            _ => ExampleMessageTemperature::Other(self.temperature_phys_val()),
        }
    }
    /// Returns the physical value of `Temperature`, even if the raw value has a description.
    ///
    /// - Factor: -0.01
    /// - Offset: 4100
    #[inline(always)]
    pub fn temperature_phys_val(&self) -> f32 {
        let signal = (u16::from(self.raw[0] & 0x0f) << 8) | u16::from(self.raw[1]);
        let factor = -0.01_f32;
        let offset = 4100_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `Temperature`.
    ///
    /// - Start bit: 3
    /// - Signal size: 12 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn temperature_raw_val(&self) -> u16 {
        (u16::from(self.raw[0] & 0x0f) << 8) | u16::from(self.raw[1])
    }
    /// Sets the raw value of `Temperature`.
    #[inline(always)]
    pub fn set_temperature_raw_val(&mut self, value: u16) {
        self.raw[0] = (self.raw[0] & 0xf0) | ((value >> 8).to_le_bytes()[0] & 0x0f);
        self.raw[1] = value.to_le_bytes()[0];
    }
    /// Sets the value of `Temperature`.
    #[inline(always)]
    pub fn set_temperature(
        &mut self,
        value: ExampleMessageTemperature,
    ) -> Result<(), CanError> {
        let value = match value {
            ExampleMessageTemperature::Error => 4095,
            ExampleMessageTemperature::Init => 4094,
            ExampleMessageTemperature::Other(v) => {
                return self.set_temperature_phys_val(v);
            }
        };
        self.set_temperature_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `Temperature`.
    #[inline(always)]
    pub fn set_temperature_phys_val(&mut self, value: f32) -> Result<(), CanError> {
        if !(4070_f32..=4100_f32).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: ExampleMessage::MESSAGE_ID,
                signal: Some("Temperature"),
            });
        }
        let factor = -0.01_f32;
        let offset = 4100_f32;
        let value = (value - offset) / factor;
        if !(value > -0.5_f32 && value < 4095.5_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: ExampleMessage::MESSAGE_ID,
                signal: Some("Temperature"),
            });
        }
        let value = (value + 0.49999997_f32) as u16;
        let value = value.clamp(0, 4095);
        self.raw[0] = (self.raw[0] & 0xf0) | ((value >> 8).to_le_bytes()[0] & 0x0f);
        self.raw[1] = value.to_le_bytes()[0];
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for ExampleMessage {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 2 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 2];
        raw.copy_from_slice(&payload[..2]);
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
/// Defined values for Temperature
#[derive(Clone, Copy, PartialEq)]
pub enum ExampleMessageTemperature {
    Error,
    Init,
    /// The physical value, if the raw value has no description.
    Other(f32),
}
impl From<ExampleMessageTemperature> for f32 {
    fn from(val: ExampleMessageTemperature) -> f32 {
        let signal: u16 = match val {
            ExampleMessageTemperature::Error => 4095,
            ExampleMessageTemperature::Init => 4094,
            ExampleMessageTemperature::Other(x) => return x,
        };
        let factor = -0.01_f32;
        let offset = 4100_f32;
        (signal as f32) * factor + offset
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
