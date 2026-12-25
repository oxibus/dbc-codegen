/// The name of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_NAME: &str = "choices_issue_with_name";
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
    /// TestMessage
    TestMessage(TestMessage),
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
            TestMessage::MESSAGE_ID => {
                Messages::TestMessage(TestMessage::try_from(payload)?)
            }
            id => return Err(CanError::UnknownMessageId(id)),
        };
        Ok(res)
    }
}
/// TestMessage
///
/// - Extended ID: 589824 (0x90000)
/// - Size: 1 bytes
#[allow(clippy::pedantic)]
#[derive(Clone, Copy)]
pub struct TestMessage {
    raw: [u8; 1],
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
impl TestMessage {
    pub const MESSAGE_ID: embedded_can::Id = Id::Extended(
        ExtendedId::new(0x90000).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 1;
    /// Constructs a new `TestMessage` message from values.
    pub fn new(
        signal_with_choices: TestMessageSignalWithChoices,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 1] };
        res.set_signal_with_choices(signal_with_choices)?;
        Ok(res)
    }
    /// Returns the raw `TestMessage` message payload.
    pub fn raw(&self) -> &[u8; 1] {
        &self.raw
    }
    /// Returns the value of `SignalWithChoices`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn signal_with_choices(&self) -> TestMessageSignalWithChoices {
        let signal = self.raw[0] & 0x01;
        match signal {
            1 => TestMessageSignalWithChoices::SignalWithChoicesCmdRespOk,
            0 => TestMessageSignalWithChoices::SignalWithChoicesCmdRespErr,
            _ => {
                TestMessageSignalWithChoices::_Other(self.signal_with_choices_phys_val())
            }
        }
    }
    #[inline(always)]
    fn signal_with_choices_phys_val(&self) -> bool {
        self.signal_with_choices_raw_val() == 1
    }
    /// Returns the raw value of `SignalWithChoices`.
    ///
    /// - Start bit: 0
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn signal_with_choices_raw_val(&self) -> u8 {
        self.raw[0] & 0x01
    }
    /// Sets the raw value of `SignalWithChoices`.
    #[inline(always)]
    pub fn set_signal_with_choices_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0xfe) | (value & 0x01);
    }
    /// Sets the value of `SignalWithChoices`.
    #[inline(always)]
    pub fn set_signal_with_choices(
        &mut self,
        value: TestMessageSignalWithChoices,
    ) -> Result<(), CanError> {
        let value = bool::from(value);
        let value = value as u8;
        self.raw[0] = (self.raw[0] & 0xfe) | (value & 0x01);
        Ok(())
    }
}
#[allow(clippy::pedantic)]
impl core::convert::TryFrom<&[u8]> for TestMessage {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 1 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 1];
        raw.copy_from_slice(&payload[..1]);
        Ok(Self { raw })
    }
}
#[allow(clippy::pedantic)]
impl embedded_can::Frame for TestMessage {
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
/// Defined values for SignalWithChoices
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
#[derive(Clone, Copy, PartialEq)]
pub enum TestMessageSignalWithChoices {
    SignalWithChoicesCmdRespOk,
    SignalWithChoicesCmdRespErr,
    _Other(bool),
}
#[allow(clippy::pedantic)]
impl From<TestMessageSignalWithChoices> for bool {
    fn from(val: TestMessageSignalWithChoices) -> bool {
        match val {
            TestMessageSignalWithChoices::SignalWithChoicesCmdRespOk => true,
            TestMessageSignalWithChoices::SignalWithChoicesCmdRespErr => false,
            TestMessageSignalWithChoices::_Other(x) => x,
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
