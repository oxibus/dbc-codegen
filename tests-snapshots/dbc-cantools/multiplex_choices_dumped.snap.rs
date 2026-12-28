/// The name of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_NAME: &str = "multiplex_choices_dumped";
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
    /// Message2
    Message2(Message2),
    /// Message3
    Message3(Message3),
}
impl Messages {
    /// Read message from CAN frame
    #[inline(never)]
    pub fn from_can_message(id: Id, payload: &[u8]) -> Result<Self, CanError> {
        let res = match id {
            Message1::MESSAGE_ID => Messages::Message1(Message1::try_from(payload)?),
            Message2::MESSAGE_ID => Messages::Message2(Message2::try_from(payload)?),
            Message3::MESSAGE_ID => Messages::Message3(Message3::try_from(payload)?),
            id => return Err(CanError::UnknownMessageId(id)),
        };
        Ok(res)
    }
}
/// Message1
///
/// - Extended ID: 1193046 (0x123456)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct Message1 {
    raw: [u8; 8],
}
impl Message1 {
    pub const MESSAGE_ID: embedded_can::Id = Id::Extended(
        ExtendedId::new(0x123456).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const MULTIPLEXOR_MIN: u8 = 0_u8;
    pub const MULTIPLEXOR_MAX: u8 = 63_u8;
    /// Constructs a new `Message1` message from values.
    pub fn new(multiplexor: u8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_multiplexor(multiplexor)?;
        Ok(res)
    }
    /// Returns the raw `Message1` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the raw value of `Multiplexor`.
    ///
    /// - Start bit: 2
    /// - Signal size: 6 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn multiplexor_raw_val(&self) -> u8 {
        self.raw[0] >> 2
    }
    /// Sets the raw value of `Multiplexor`.
    #[allow(dead_code)]
    #[inline(always)]
    fn set_multiplexor_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0x03) | ((value << 2) & 0xfc);
    }
    /// Selects the active multiplexed sub-message for `Multiplexor`.
    pub fn multiplexor_multiplexed(&self) -> Result<Message1MultiplexorIndex, CanError> {
        match self.multiplexor_raw_val() {
            8 => {
                Ok(
                    Message1MultiplexorIndex::M8(Message1MultiplexorM8 {
                        raw: self.raw,
                    }),
                )
            }
            16 => {
                Ok(
                    Message1MultiplexorIndex::M16(Message1MultiplexorM16 {
                        raw: self.raw,
                    }),
                )
            }
            24 => {
                Ok(
                    Message1MultiplexorIndex::M24(Message1MultiplexorM24 {
                        raw: self.raw,
                    }),
                )
            }
            index => {
                Err(CanError::InvalidMultiplexor {
                    message_id: Message1::MESSAGE_ID,
                    multiplexor: index.into(),
                })
            }
        }
    }
    /// Sets the value of `Multiplexor`.
    #[inline(always)]
    fn set_multiplexor(&mut self, value: u8) -> Result<(), CanError> {
        if !(0..=63).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Message1::MESSAGE_ID,
                signal: Some("Multiplexor"),
            });
        }
        self.raw[0] = (self.raw[0] & 0x03) | ((value << 2) & 0xfc);
        Ok(())
    }
    /// Sets the raw value of `Multiplexor` to 8, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m8(&mut self, value: Message1MultiplexorM8) -> Result<(), CanError> {
        self.raw[2] = (self.raw[2] & 0x73) | (value.raw[2] & 0x8c);
        self.raw[3] = (self.raw[3] & 0xca) | (value.raw[3] & 0x35);
        self.raw[4] = (self.raw[4] & 0x3c) | (value.raw[4] & 0xc3);
        self.set_multiplexor_raw_val(8);
        Ok(())
    }
    /// Sets the raw value of `Multiplexor` to 16, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m16(&mut self, value: Message1MultiplexorM16) -> Result<(), CanError> {
        self.raw[2] = (self.raw[2] & 0x73) | (value.raw[2] & 0x8c);
        self.raw[3] = (self.raw[3] & 0xca) | (value.raw[3] & 0x35);
        self.raw[4] = (self.raw[4] & 0x3c) | (value.raw[4] & 0xc3);
        self.set_multiplexor_raw_val(16);
        Ok(())
    }
    /// Sets the raw value of `Multiplexor` to 24, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m24(&mut self, value: Message1MultiplexorM24) -> Result<(), CanError> {
        self.raw[2] = (self.raw[2] & 0x73) | (value.raw[2] & 0x8c);
        self.raw[3] = (self.raw[3] & 0xca) | (value.raw[3] & 0x35);
        self.raw[4] = (self.raw[4] & 0x3c) | (value.raw[4] & 0xc3);
        self.set_multiplexor_raw_val(24);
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
/// Defined values for BIT_L
#[derive(Clone, Copy, PartialEq)]
pub enum Message1BitL {
    Off,
    On,
    /// The physical value, if the raw value has no description.
    Other(bool),
}
impl From<Message1BitL> for bool {
    fn from(val: Message1BitL) -> bool {
        match val {
            Message1BitL::Off => false,
            Message1BitL::On => true,
            Message1BitL::Other(x) => x,
        }
    }
}
/// Defined values for Multiplexor
#[derive(Clone, Copy, PartialEq)]
pub enum Message1Multiplexor {
    Multiplexor8,
    Multiplexor16,
    Multiplexor24,
    /// The physical value, if the raw value has no description.
    Other(u8),
}
impl From<Message1Multiplexor> for u8 {
    fn from(val: Message1Multiplexor) -> u8 {
        match val {
            Message1Multiplexor::Multiplexor8 => 8,
            Message1Multiplexor::Multiplexor16 => 16,
            Message1Multiplexor::Multiplexor24 => 24,
            Message1Multiplexor::Other(x) => x,
        }
    }
}
/// Defined values for multiplexed signal Message1
#[derive(Clone, Copy)]
pub enum Message1MultiplexorIndex {
    M8(Message1MultiplexorM8),
    M16(Message1MultiplexorM16),
    M24(Message1MultiplexorM24),
}
#[derive(Clone, Copy)]
pub struct Message1MultiplexorM8 {
    raw: [u8; 8],
}
impl Default for Message1MultiplexorM8 {
    fn default() -> Self {
        Self::new()
    }
}
impl Message1MultiplexorM8 {
    pub fn new() -> Self {
        Self { raw: [0x00; 8] }
    }
    /// Returns the value of `BIT_L`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn bit_l(&self) -> Message1BitL {
        match self.bit_l_raw_val() {
            0 => Message1BitL::Off,
            1 => Message1BitL::On,
            _ => Message1BitL::Other(self.bit_l_phys_val()),
        }
    }
    /// Returns the physical value of `BIT_L`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_l_phys_val(&self) -> bool {
        self.bit_l_raw_val() == 1
    }
    /// Returns the raw value of `BIT_L`.
    ///
    /// - Start bit: 24
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_l_raw_val(&self) -> u8 {
        self.raw[3] & 0x01
    }
    /// Sets the raw value of `BIT_L`.
    #[inline(always)]
    pub fn set_bit_l_raw_val(&mut self, value: u8) {
        self.raw[3] = (self.raw[3] & 0xfe) | (value & 0x01);
    }
    /// Sets the value of `BIT_L`.
    #[inline(always)]
    pub fn set_bit_l(&mut self, value: Message1BitL) -> Result<(), CanError> {
        let value = match value {
            Message1BitL::Off => 0,
            Message1BitL::On => 1,
            Message1BitL::Other(v) => return self.set_bit_l_phys_val(v),
        };
        self.set_bit_l_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `BIT_L`.
    #[inline(always)]
    pub fn set_bit_l_phys_val(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[3] = (self.raw[3] & 0xfe) | (value & 0x01);
        Ok(())
    }
    /// Returns the value of `BIT_G`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_g(&self) -> bool {
        self.bit_g_raw_val() == 1
    }
    /// Returns the raw value of `BIT_G`.
    ///
    /// - Start bit: 23
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_g_raw_val(&self) -> u8 {
        self.raw[2] >> 7
    }
    /// Sets the raw value of `BIT_G`.
    #[inline(always)]
    pub fn set_bit_g_raw_val(&mut self, value: u8) {
        self.raw[2] = (self.raw[2] & 0x7f) | ((value << 7) & 0x80);
    }
    /// Sets the value of `BIT_G`.
    #[inline(always)]
    pub fn set_bit_g(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[2] = (self.raw[2] & 0x7f) | ((value << 7) & 0x80);
        Ok(())
    }
    /// Returns the value of `BIT_C`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_c(&self) -> bool {
        self.bit_c_raw_val() == 1
    }
    /// Returns the raw value of `BIT_C`.
    ///
    /// - Start bit: 19
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_c_raw_val(&self) -> u8 {
        (self.raw[2] >> 3) & 0x01
    }
    /// Sets the raw value of `BIT_C`.
    #[inline(always)]
    pub fn set_bit_c_raw_val(&mut self, value: u8) {
        self.raw[2] = (self.raw[2] & 0xf7) | ((value << 3) & 0x08);
    }
    /// Sets the value of `BIT_C`.
    #[inline(always)]
    pub fn set_bit_c(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[2] = (self.raw[2] & 0xf7) | ((value << 3) & 0x08);
        Ok(())
    }
    /// Returns the value of `BIT_J`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_j(&self) -> bool {
        self.bit_j_raw_val() == 1
    }
    /// Returns the raw value of `BIT_J`.
    ///
    /// - Start bit: 18
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_j_raw_val(&self) -> u8 {
        (self.raw[2] >> 2) & 0x01
    }
    /// Sets the raw value of `BIT_J`.
    #[inline(always)]
    pub fn set_bit_j_raw_val(&mut self, value: u8) {
        self.raw[2] = (self.raw[2] & 0xfb) | ((value << 2) & 0x04);
    }
    /// Sets the value of `BIT_J`.
    #[inline(always)]
    pub fn set_bit_j(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[2] = (self.raw[2] & 0xfb) | ((value << 2) & 0x04);
        Ok(())
    }
}
#[derive(Clone, Copy)]
pub struct Message1MultiplexorM16 {
    raw: [u8; 8],
}
impl Default for Message1MultiplexorM16 {
    fn default() -> Self {
        Self::new()
    }
}
impl Message1MultiplexorM16 {
    pub fn new() -> Self {
        Self { raw: [0x00; 8] }
    }
    /// Returns the value of `BIT_L`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn bit_l(&self) -> Message1BitL {
        match self.bit_l_raw_val() {
            0 => Message1BitL::Off,
            1 => Message1BitL::On,
            _ => Message1BitL::Other(self.bit_l_phys_val()),
        }
    }
    /// Returns the physical value of `BIT_L`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_l_phys_val(&self) -> bool {
        self.bit_l_raw_val() == 1
    }
    /// Returns the raw value of `BIT_L`.
    ///
    /// - Start bit: 24
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_l_raw_val(&self) -> u8 {
        self.raw[3] & 0x01
    }
    /// Sets the raw value of `BIT_L`.
    #[inline(always)]
    pub fn set_bit_l_raw_val(&mut self, value: u8) {
        self.raw[3] = (self.raw[3] & 0xfe) | (value & 0x01);
    }
    /// Sets the value of `BIT_L`.
    #[inline(always)]
    pub fn set_bit_l(&mut self, value: Message1BitL) -> Result<(), CanError> {
        let value = match value {
            Message1BitL::Off => 0,
            Message1BitL::On => 1,
            Message1BitL::Other(v) => return self.set_bit_l_phys_val(v),
        };
        self.set_bit_l_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `BIT_L`.
    #[inline(always)]
    pub fn set_bit_l_phys_val(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[3] = (self.raw[3] & 0xfe) | (value & 0x01);
        Ok(())
    }
    /// Returns the value of `BIT_G`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_g(&self) -> bool {
        self.bit_g_raw_val() == 1
    }
    /// Returns the raw value of `BIT_G`.
    ///
    /// - Start bit: 23
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_g_raw_val(&self) -> u8 {
        self.raw[2] >> 7
    }
    /// Sets the raw value of `BIT_G`.
    #[inline(always)]
    pub fn set_bit_g_raw_val(&mut self, value: u8) {
        self.raw[2] = (self.raw[2] & 0x7f) | ((value << 7) & 0x80);
    }
    /// Sets the value of `BIT_G`.
    #[inline(always)]
    pub fn set_bit_g(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[2] = (self.raw[2] & 0x7f) | ((value << 7) & 0x80);
        Ok(())
    }
    /// Returns the value of `BIT_C`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_c(&self) -> bool {
        self.bit_c_raw_val() == 1
    }
    /// Returns the raw value of `BIT_C`.
    ///
    /// - Start bit: 19
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_c_raw_val(&self) -> u8 {
        (self.raw[2] >> 3) & 0x01
    }
    /// Sets the raw value of `BIT_C`.
    #[inline(always)]
    pub fn set_bit_c_raw_val(&mut self, value: u8) {
        self.raw[2] = (self.raw[2] & 0xf7) | ((value << 3) & 0x08);
    }
    /// Sets the value of `BIT_C`.
    #[inline(always)]
    pub fn set_bit_c(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[2] = (self.raw[2] & 0xf7) | ((value << 3) & 0x08);
        Ok(())
    }
    /// Returns the value of `BIT_J`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_j(&self) -> bool {
        self.bit_j_raw_val() == 1
    }
    /// Returns the raw value of `BIT_J`.
    ///
    /// - Start bit: 18
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_j_raw_val(&self) -> u8 {
        (self.raw[2] >> 2) & 0x01
    }
    /// Sets the raw value of `BIT_J`.
    #[inline(always)]
    pub fn set_bit_j_raw_val(&mut self, value: u8) {
        self.raw[2] = (self.raw[2] & 0xfb) | ((value << 2) & 0x04);
    }
    /// Sets the value of `BIT_J`.
    #[inline(always)]
    pub fn set_bit_j(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[2] = (self.raw[2] & 0xfb) | ((value << 2) & 0x04);
        Ok(())
    }
}
#[derive(Clone, Copy)]
pub struct Message1MultiplexorM24 {
    raw: [u8; 8],
}
impl Default for Message1MultiplexorM24 {
    fn default() -> Self {
        Self::new()
    }
}
impl Message1MultiplexorM24 {
    pub fn new() -> Self {
        Self { raw: [0x00; 8] }
    }
    /// Returns the value of `BIT_F`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_f(&self) -> bool {
        self.bit_f_raw_val() == 1
    }
    /// Returns the raw value of `BIT_F`.
    ///
    /// - Start bit: 39
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_f_raw_val(&self) -> u8 {
        self.raw[4] >> 7
    }
    /// Sets the raw value of `BIT_F`.
    #[inline(always)]
    pub fn set_bit_f_raw_val(&mut self, value: u8) {
        self.raw[4] = (self.raw[4] & 0x7f) | ((value << 7) & 0x80);
    }
    /// Sets the value of `BIT_F`.
    #[inline(always)]
    pub fn set_bit_f(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[4] = (self.raw[4] & 0x7f) | ((value << 7) & 0x80);
        Ok(())
    }
    /// Returns the value of `BIT_H`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_h(&self) -> bool {
        self.bit_h_raw_val() == 1
    }
    /// Returns the raw value of `BIT_H`.
    ///
    /// - Start bit: 38
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_h_raw_val(&self) -> u8 {
        (self.raw[4] >> 6) & 0x01
    }
    /// Sets the raw value of `BIT_H`.
    #[inline(always)]
    pub fn set_bit_h_raw_val(&mut self, value: u8) {
        self.raw[4] = (self.raw[4] & 0xbf) | ((value << 6) & 0x40);
    }
    /// Sets the value of `BIT_H`.
    #[inline(always)]
    pub fn set_bit_h(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[4] = (self.raw[4] & 0xbf) | ((value << 6) & 0x40);
        Ok(())
    }
    /// Returns the value of `BIT_B`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_b(&self) -> bool {
        self.bit_b_raw_val() == 1
    }
    /// Returns the raw value of `BIT_B`.
    ///
    /// - Start bit: 33
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_b_raw_val(&self) -> u8 {
        (self.raw[4] >> 1) & 0x01
    }
    /// Sets the raw value of `BIT_B`.
    #[inline(always)]
    pub fn set_bit_b_raw_val(&mut self, value: u8) {
        self.raw[4] = (self.raw[4] & 0xfd) | ((value << 1) & 0x02);
    }
    /// Sets the value of `BIT_B`.
    #[inline(always)]
    pub fn set_bit_b(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[4] = (self.raw[4] & 0xfd) | ((value << 1) & 0x02);
        Ok(())
    }
    /// Returns the value of `BIT_D`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_d(&self) -> bool {
        self.bit_d_raw_val() == 1
    }
    /// Returns the raw value of `BIT_D`.
    ///
    /// - Start bit: 32
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_d_raw_val(&self) -> u8 {
        self.raw[4] & 0x01
    }
    /// Sets the raw value of `BIT_D`.
    #[inline(always)]
    pub fn set_bit_d_raw_val(&mut self, value: u8) {
        self.raw[4] = (self.raw[4] & 0xfe) | (value & 0x01);
    }
    /// Sets the value of `BIT_D`.
    #[inline(always)]
    pub fn set_bit_d(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[4] = (self.raw[4] & 0xfe) | (value & 0x01);
        Ok(())
    }
    /// Returns the value of `BIT_E`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_e(&self) -> bool {
        self.bit_e_raw_val() == 1
    }
    /// Returns the raw value of `BIT_E`.
    ///
    /// - Start bit: 29
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_e_raw_val(&self) -> u8 {
        (self.raw[3] >> 5) & 0x01
    }
    /// Sets the raw value of `BIT_E`.
    #[inline(always)]
    pub fn set_bit_e_raw_val(&mut self, value: u8) {
        self.raw[3] = (self.raw[3] & 0xdf) | ((value << 5) & 0x20);
    }
    /// Sets the value of `BIT_E`.
    #[inline(always)]
    pub fn set_bit_e(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[3] = (self.raw[3] & 0xdf) | ((value << 5) & 0x20);
        Ok(())
    }
    /// Returns the value of `BIT_K`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_k(&self) -> bool {
        self.bit_k_raw_val() == 1
    }
    /// Returns the raw value of `BIT_K`.
    ///
    /// - Start bit: 28
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_k_raw_val(&self) -> u8 {
        (self.raw[3] >> 4) & 0x01
    }
    /// Sets the raw value of `BIT_K`.
    #[inline(always)]
    pub fn set_bit_k_raw_val(&mut self, value: u8) {
        self.raw[3] = (self.raw[3] & 0xef) | ((value << 4) & 0x10);
    }
    /// Sets the value of `BIT_K`.
    #[inline(always)]
    pub fn set_bit_k(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[3] = (self.raw[3] & 0xef) | ((value << 4) & 0x10);
        Ok(())
    }
    /// Returns the value of `BIT_A`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_a(&self) -> bool {
        self.bit_a_raw_val() == 1
    }
    /// Returns the raw value of `BIT_A`.
    ///
    /// - Start bit: 26
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_a_raw_val(&self) -> u8 {
        (self.raw[3] >> 2) & 0x01
    }
    /// Sets the raw value of `BIT_A`.
    #[inline(always)]
    pub fn set_bit_a_raw_val(&mut self, value: u8) {
        self.raw[3] = (self.raw[3] & 0xfb) | ((value << 2) & 0x04);
    }
    /// Sets the value of `BIT_A`.
    #[inline(always)]
    pub fn set_bit_a(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[3] = (self.raw[3] & 0xfb) | ((value << 2) & 0x04);
        Ok(())
    }
    /// Returns the value of `BIT_L`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn bit_l(&self) -> Message1BitL {
        match self.bit_l_raw_val() {
            0 => Message1BitL::Off,
            1 => Message1BitL::On,
            _ => Message1BitL::Other(self.bit_l_phys_val()),
        }
    }
    /// Returns the physical value of `BIT_L`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_l_phys_val(&self) -> bool {
        self.bit_l_raw_val() == 1
    }
    /// Returns the raw value of `BIT_L`.
    ///
    /// - Start bit: 24
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_l_raw_val(&self) -> u8 {
        self.raw[3] & 0x01
    }
    /// Sets the raw value of `BIT_L`.
    #[inline(always)]
    pub fn set_bit_l_raw_val(&mut self, value: u8) {
        self.raw[3] = (self.raw[3] & 0xfe) | (value & 0x01);
    }
    /// Sets the value of `BIT_L`.
    #[inline(always)]
    pub fn set_bit_l(&mut self, value: Message1BitL) -> Result<(), CanError> {
        let value = match value {
            Message1BitL::Off => 0,
            Message1BitL::On => 1,
            Message1BitL::Other(v) => return self.set_bit_l_phys_val(v),
        };
        self.set_bit_l_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `BIT_L`.
    #[inline(always)]
    pub fn set_bit_l_phys_val(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[3] = (self.raw[3] & 0xfe) | (value & 0x01);
        Ok(())
    }
    /// Returns the value of `BIT_G`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_g(&self) -> bool {
        self.bit_g_raw_val() == 1
    }
    /// Returns the raw value of `BIT_G`.
    ///
    /// - Start bit: 23
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_g_raw_val(&self) -> u8 {
        self.raw[2] >> 7
    }
    /// Sets the raw value of `BIT_G`.
    #[inline(always)]
    pub fn set_bit_g_raw_val(&mut self, value: u8) {
        self.raw[2] = (self.raw[2] & 0x7f) | ((value << 7) & 0x80);
    }
    /// Sets the value of `BIT_G`.
    #[inline(always)]
    pub fn set_bit_g(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[2] = (self.raw[2] & 0x7f) | ((value << 7) & 0x80);
        Ok(())
    }
    /// Returns the value of `BIT_C`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_c(&self) -> bool {
        self.bit_c_raw_val() == 1
    }
    /// Returns the raw value of `BIT_C`.
    ///
    /// - Start bit: 19
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_c_raw_val(&self) -> u8 {
        (self.raw[2] >> 3) & 0x01
    }
    /// Sets the raw value of `BIT_C`.
    #[inline(always)]
    pub fn set_bit_c_raw_val(&mut self, value: u8) {
        self.raw[2] = (self.raw[2] & 0xf7) | ((value << 3) & 0x08);
    }
    /// Sets the value of `BIT_C`.
    #[inline(always)]
    pub fn set_bit_c(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[2] = (self.raw[2] & 0xf7) | ((value << 3) & 0x08);
        Ok(())
    }
    /// Returns the value of `BIT_J`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_j(&self) -> bool {
        self.bit_j_raw_val() == 1
    }
    /// Returns the raw value of `BIT_J`.
    ///
    /// - Start bit: 18
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_j_raw_val(&self) -> u8 {
        (self.raw[2] >> 2) & 0x01
    }
    /// Sets the raw value of `BIT_J`.
    #[inline(always)]
    pub fn set_bit_j_raw_val(&mut self, value: u8) {
        self.raw[2] = (self.raw[2] & 0xfb) | ((value << 2) & 0x04);
    }
    /// Sets the value of `BIT_J`.
    #[inline(always)]
    pub fn set_bit_j(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[2] = (self.raw[2] & 0xfb) | ((value << 2) & 0x04);
        Ok(())
    }
}
/// Message2
///
/// - Extended ID: 1193047 (0x123457)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct Message2 {
    raw: [u8; 8],
}
impl Message2 {
    pub const MESSAGE_ID: embedded_can::Id = Id::Extended(
        ExtendedId::new(0x123457).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const MULTIPLEXOR_MIN: u8 = 0_u8;
    pub const MULTIPLEXOR_MAX: u8 = 63_u8;
    /// Constructs a new `Message2` message from values.
    pub fn new(multiplexor: u8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_multiplexor(multiplexor)?;
        Ok(res)
    }
    /// Returns the raw `Message2` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the raw value of `Multiplexor`.
    ///
    /// - Start bit: 2
    /// - Signal size: 6 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn multiplexor_raw_val(&self) -> u8 {
        self.raw[0] >> 2
    }
    /// Sets the raw value of `Multiplexor`.
    #[allow(dead_code)]
    #[inline(always)]
    fn set_multiplexor_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0x03) | ((value << 2) & 0xfc);
    }
    /// Selects the active multiplexed sub-message for `Multiplexor`.
    pub fn multiplexor_multiplexed(&self) -> Result<Message2MultiplexorIndex, CanError> {
        match self.multiplexor_raw_val() {
            8 => {
                Ok(
                    Message2MultiplexorIndex::M8(Message2MultiplexorM8 {
                        raw: self.raw,
                    }),
                )
            }
            16 => {
                Ok(
                    Message2MultiplexorIndex::M16(Message2MultiplexorM16 {
                        raw: self.raw,
                    }),
                )
            }
            24 => {
                Ok(
                    Message2MultiplexorIndex::M24(Message2MultiplexorM24 {
                        raw: self.raw,
                    }),
                )
            }
            index => {
                Err(CanError::InvalidMultiplexor {
                    message_id: Message2::MESSAGE_ID,
                    multiplexor: index.into(),
                })
            }
        }
    }
    /// Sets the value of `Multiplexor`.
    #[inline(always)]
    fn set_multiplexor(&mut self, value: u8) -> Result<(), CanError> {
        if !(0..=63).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Message2::MESSAGE_ID,
                signal: Some("Multiplexor"),
            });
        }
        self.raw[0] = (self.raw[0] & 0x03) | ((value << 2) & 0xfc);
        Ok(())
    }
    /// Sets the raw value of `Multiplexor` to 8, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m8(&mut self, value: Message2MultiplexorM8) -> Result<(), CanError> {
        self.raw[2] = (self.raw[2] & 0x73) | (value.raw[2] & 0x8c);
        self.raw[3] = (self.raw[3] & 0xca) | (value.raw[3] & 0x35);
        self.raw[4] = (self.raw[4] & 0x3c) | (value.raw[4] & 0xc3);
        self.set_multiplexor_raw_val(8);
        Ok(())
    }
    /// Sets the raw value of `Multiplexor` to 16, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m16(&mut self, value: Message2MultiplexorM16) -> Result<(), CanError> {
        self.raw[2] = (self.raw[2] & 0x73) | (value.raw[2] & 0x8c);
        self.raw[3] = (self.raw[3] & 0xca) | (value.raw[3] & 0x35);
        self.raw[4] = (self.raw[4] & 0x3c) | (value.raw[4] & 0xc3);
        self.set_multiplexor_raw_val(16);
        Ok(())
    }
    /// Sets the raw value of `Multiplexor` to 24, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m24(&mut self, value: Message2MultiplexorM24) -> Result<(), CanError> {
        self.raw[2] = (self.raw[2] & 0x73) | (value.raw[2] & 0x8c);
        self.raw[3] = (self.raw[3] & 0xca) | (value.raw[3] & 0x35);
        self.raw[4] = (self.raw[4] & 0x3c) | (value.raw[4] & 0xc3);
        self.set_multiplexor_raw_val(24);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for Message2 {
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
impl embedded_can::Frame for Message2 {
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
/// Defined values for Multiplexor
#[derive(Clone, Copy, PartialEq)]
pub enum Message2Multiplexor {
    Multiplexor4NoSignals,
    Multiplexor8,
    Multiplexor16,
    Multiplexor24,
    /// The physical value, if the raw value has no description.
    Other(u8),
}
impl From<Message2Multiplexor> for u8 {
    fn from(val: Message2Multiplexor) -> u8 {
        match val {
            Message2Multiplexor::Multiplexor4NoSignals => 4,
            Message2Multiplexor::Multiplexor8 => 8,
            Message2Multiplexor::Multiplexor16 => 16,
            Message2Multiplexor::Multiplexor24 => 24,
            Message2Multiplexor::Other(x) => x,
        }
    }
}
/// Defined values for multiplexed signal Message2
#[derive(Clone, Copy)]
pub enum Message2MultiplexorIndex {
    M8(Message2MultiplexorM8),
    M16(Message2MultiplexorM16),
    M24(Message2MultiplexorM24),
}
#[derive(Clone, Copy)]
pub struct Message2MultiplexorM8 {
    raw: [u8; 8],
}
impl Default for Message2MultiplexorM8 {
    fn default() -> Self {
        Self::new()
    }
}
impl Message2MultiplexorM8 {
    pub fn new() -> Self {
        Self { raw: [0x00; 8] }
    }
    /// Returns the value of `BIT_L`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_l(&self) -> bool {
        self.bit_l_raw_val() == 1
    }
    /// Returns the raw value of `BIT_L`.
    ///
    /// - Start bit: 24
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_l_raw_val(&self) -> u8 {
        self.raw[3] & 0x01
    }
    /// Sets the raw value of `BIT_L`.
    #[inline(always)]
    pub fn set_bit_l_raw_val(&mut self, value: u8) {
        self.raw[3] = (self.raw[3] & 0xfe) | (value & 0x01);
    }
    /// Sets the value of `BIT_L`.
    #[inline(always)]
    pub fn set_bit_l(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[3] = (self.raw[3] & 0xfe) | (value & 0x01);
        Ok(())
    }
    /// Returns the value of `BIT_G`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_g(&self) -> bool {
        self.bit_g_raw_val() == 1
    }
    /// Returns the raw value of `BIT_G`.
    ///
    /// - Start bit: 23
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_g_raw_val(&self) -> u8 {
        self.raw[2] >> 7
    }
    /// Sets the raw value of `BIT_G`.
    #[inline(always)]
    pub fn set_bit_g_raw_val(&mut self, value: u8) {
        self.raw[2] = (self.raw[2] & 0x7f) | ((value << 7) & 0x80);
    }
    /// Sets the value of `BIT_G`.
    #[inline(always)]
    pub fn set_bit_g(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[2] = (self.raw[2] & 0x7f) | ((value << 7) & 0x80);
        Ok(())
    }
    /// Returns the value of `BIT_C`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_c(&self) -> bool {
        self.bit_c_raw_val() == 1
    }
    /// Returns the raw value of `BIT_C`.
    ///
    /// - Start bit: 19
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_c_raw_val(&self) -> u8 {
        (self.raw[2] >> 3) & 0x01
    }
    /// Sets the raw value of `BIT_C`.
    #[inline(always)]
    pub fn set_bit_c_raw_val(&mut self, value: u8) {
        self.raw[2] = (self.raw[2] & 0xf7) | ((value << 3) & 0x08);
    }
    /// Sets the value of `BIT_C`.
    #[inline(always)]
    pub fn set_bit_c(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[2] = (self.raw[2] & 0xf7) | ((value << 3) & 0x08);
        Ok(())
    }
    /// Returns the value of `BIT_J`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_j(&self) -> bool {
        self.bit_j_raw_val() == 1
    }
    /// Returns the raw value of `BIT_J`.
    ///
    /// - Start bit: 18
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_j_raw_val(&self) -> u8 {
        (self.raw[2] >> 2) & 0x01
    }
    /// Sets the raw value of `BIT_J`.
    #[inline(always)]
    pub fn set_bit_j_raw_val(&mut self, value: u8) {
        self.raw[2] = (self.raw[2] & 0xfb) | ((value << 2) & 0x04);
    }
    /// Sets the value of `BIT_J`.
    #[inline(always)]
    pub fn set_bit_j(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[2] = (self.raw[2] & 0xfb) | ((value << 2) & 0x04);
        Ok(())
    }
}
#[derive(Clone, Copy)]
pub struct Message2MultiplexorM16 {
    raw: [u8; 8],
}
impl Default for Message2MultiplexorM16 {
    fn default() -> Self {
        Self::new()
    }
}
impl Message2MultiplexorM16 {
    pub fn new() -> Self {
        Self { raw: [0x00; 8] }
    }
    /// Returns the value of `BIT_L`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_l(&self) -> bool {
        self.bit_l_raw_val() == 1
    }
    /// Returns the raw value of `BIT_L`.
    ///
    /// - Start bit: 24
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_l_raw_val(&self) -> u8 {
        self.raw[3] & 0x01
    }
    /// Sets the raw value of `BIT_L`.
    #[inline(always)]
    pub fn set_bit_l_raw_val(&mut self, value: u8) {
        self.raw[3] = (self.raw[3] & 0xfe) | (value & 0x01);
    }
    /// Sets the value of `BIT_L`.
    #[inline(always)]
    pub fn set_bit_l(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[3] = (self.raw[3] & 0xfe) | (value & 0x01);
        Ok(())
    }
    /// Returns the value of `BIT_G`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_g(&self) -> bool {
        self.bit_g_raw_val() == 1
    }
    /// Returns the raw value of `BIT_G`.
    ///
    /// - Start bit: 23
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_g_raw_val(&self) -> u8 {
        self.raw[2] >> 7
    }
    /// Sets the raw value of `BIT_G`.
    #[inline(always)]
    pub fn set_bit_g_raw_val(&mut self, value: u8) {
        self.raw[2] = (self.raw[2] & 0x7f) | ((value << 7) & 0x80);
    }
    /// Sets the value of `BIT_G`.
    #[inline(always)]
    pub fn set_bit_g(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[2] = (self.raw[2] & 0x7f) | ((value << 7) & 0x80);
        Ok(())
    }
    /// Returns the value of `BIT_C`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_c(&self) -> bool {
        self.bit_c_raw_val() == 1
    }
    /// Returns the raw value of `BIT_C`.
    ///
    /// - Start bit: 19
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_c_raw_val(&self) -> u8 {
        (self.raw[2] >> 3) & 0x01
    }
    /// Sets the raw value of `BIT_C`.
    #[inline(always)]
    pub fn set_bit_c_raw_val(&mut self, value: u8) {
        self.raw[2] = (self.raw[2] & 0xf7) | ((value << 3) & 0x08);
    }
    /// Sets the value of `BIT_C`.
    #[inline(always)]
    pub fn set_bit_c(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[2] = (self.raw[2] & 0xf7) | ((value << 3) & 0x08);
        Ok(())
    }
    /// Returns the value of `BIT_J`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_j(&self) -> bool {
        self.bit_j_raw_val() == 1
    }
    /// Returns the raw value of `BIT_J`.
    ///
    /// - Start bit: 18
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_j_raw_val(&self) -> u8 {
        (self.raw[2] >> 2) & 0x01
    }
    /// Sets the raw value of `BIT_J`.
    #[inline(always)]
    pub fn set_bit_j_raw_val(&mut self, value: u8) {
        self.raw[2] = (self.raw[2] & 0xfb) | ((value << 2) & 0x04);
    }
    /// Sets the value of `BIT_J`.
    #[inline(always)]
    pub fn set_bit_j(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[2] = (self.raw[2] & 0xfb) | ((value << 2) & 0x04);
        Ok(())
    }
}
#[derive(Clone, Copy)]
pub struct Message2MultiplexorM24 {
    raw: [u8; 8],
}
impl Default for Message2MultiplexorM24 {
    fn default() -> Self {
        Self::new()
    }
}
impl Message2MultiplexorM24 {
    pub fn new() -> Self {
        Self { raw: [0x00; 8] }
    }
    /// Returns the value of `BIT_F`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_f(&self) -> bool {
        self.bit_f_raw_val() == 1
    }
    /// Returns the raw value of `BIT_F`.
    ///
    /// - Start bit: 39
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_f_raw_val(&self) -> u8 {
        self.raw[4] >> 7
    }
    /// Sets the raw value of `BIT_F`.
    #[inline(always)]
    pub fn set_bit_f_raw_val(&mut self, value: u8) {
        self.raw[4] = (self.raw[4] & 0x7f) | ((value << 7) & 0x80);
    }
    /// Sets the value of `BIT_F`.
    #[inline(always)]
    pub fn set_bit_f(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[4] = (self.raw[4] & 0x7f) | ((value << 7) & 0x80);
        Ok(())
    }
    /// Returns the value of `BIT_H`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_h(&self) -> bool {
        self.bit_h_raw_val() == 1
    }
    /// Returns the raw value of `BIT_H`.
    ///
    /// - Start bit: 38
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_h_raw_val(&self) -> u8 {
        (self.raw[4] >> 6) & 0x01
    }
    /// Sets the raw value of `BIT_H`.
    #[inline(always)]
    pub fn set_bit_h_raw_val(&mut self, value: u8) {
        self.raw[4] = (self.raw[4] & 0xbf) | ((value << 6) & 0x40);
    }
    /// Sets the value of `BIT_H`.
    #[inline(always)]
    pub fn set_bit_h(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[4] = (self.raw[4] & 0xbf) | ((value << 6) & 0x40);
        Ok(())
    }
    /// Returns the value of `BIT_B`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_b(&self) -> bool {
        self.bit_b_raw_val() == 1
    }
    /// Returns the raw value of `BIT_B`.
    ///
    /// - Start bit: 33
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_b_raw_val(&self) -> u8 {
        (self.raw[4] >> 1) & 0x01
    }
    /// Sets the raw value of `BIT_B`.
    #[inline(always)]
    pub fn set_bit_b_raw_val(&mut self, value: u8) {
        self.raw[4] = (self.raw[4] & 0xfd) | ((value << 1) & 0x02);
    }
    /// Sets the value of `BIT_B`.
    #[inline(always)]
    pub fn set_bit_b(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[4] = (self.raw[4] & 0xfd) | ((value << 1) & 0x02);
        Ok(())
    }
    /// Returns the value of `BIT_D`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_d(&self) -> bool {
        self.bit_d_raw_val() == 1
    }
    /// Returns the raw value of `BIT_D`.
    ///
    /// - Start bit: 32
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_d_raw_val(&self) -> u8 {
        self.raw[4] & 0x01
    }
    /// Sets the raw value of `BIT_D`.
    #[inline(always)]
    pub fn set_bit_d_raw_val(&mut self, value: u8) {
        self.raw[4] = (self.raw[4] & 0xfe) | (value & 0x01);
    }
    /// Sets the value of `BIT_D`.
    #[inline(always)]
    pub fn set_bit_d(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[4] = (self.raw[4] & 0xfe) | (value & 0x01);
        Ok(())
    }
    /// Returns the value of `BIT_E`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_e(&self) -> bool {
        self.bit_e_raw_val() == 1
    }
    /// Returns the raw value of `BIT_E`.
    ///
    /// - Start bit: 29
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_e_raw_val(&self) -> u8 {
        (self.raw[3] >> 5) & 0x01
    }
    /// Sets the raw value of `BIT_E`.
    #[inline(always)]
    pub fn set_bit_e_raw_val(&mut self, value: u8) {
        self.raw[3] = (self.raw[3] & 0xdf) | ((value << 5) & 0x20);
    }
    /// Sets the value of `BIT_E`.
    #[inline(always)]
    pub fn set_bit_e(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[3] = (self.raw[3] & 0xdf) | ((value << 5) & 0x20);
        Ok(())
    }
    /// Returns the value of `BIT_K`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_k(&self) -> bool {
        self.bit_k_raw_val() == 1
    }
    /// Returns the raw value of `BIT_K`.
    ///
    /// - Start bit: 28
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_k_raw_val(&self) -> u8 {
        (self.raw[3] >> 4) & 0x01
    }
    /// Sets the raw value of `BIT_K`.
    #[inline(always)]
    pub fn set_bit_k_raw_val(&mut self, value: u8) {
        self.raw[3] = (self.raw[3] & 0xef) | ((value << 4) & 0x10);
    }
    /// Sets the value of `BIT_K`.
    #[inline(always)]
    pub fn set_bit_k(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[3] = (self.raw[3] & 0xef) | ((value << 4) & 0x10);
        Ok(())
    }
    /// Returns the value of `BIT_A`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_a(&self) -> bool {
        self.bit_a_raw_val() == 1
    }
    /// Returns the raw value of `BIT_A`.
    ///
    /// - Start bit: 26
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_a_raw_val(&self) -> u8 {
        (self.raw[3] >> 2) & 0x01
    }
    /// Sets the raw value of `BIT_A`.
    #[inline(always)]
    pub fn set_bit_a_raw_val(&mut self, value: u8) {
        self.raw[3] = (self.raw[3] & 0xfb) | ((value << 2) & 0x04);
    }
    /// Sets the value of `BIT_A`.
    #[inline(always)]
    pub fn set_bit_a(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[3] = (self.raw[3] & 0xfb) | ((value << 2) & 0x04);
        Ok(())
    }
    /// Returns the value of `BIT_L`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_l(&self) -> bool {
        self.bit_l_raw_val() == 1
    }
    /// Returns the raw value of `BIT_L`.
    ///
    /// - Start bit: 24
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_l_raw_val(&self) -> u8 {
        self.raw[3] & 0x01
    }
    /// Sets the raw value of `BIT_L`.
    #[inline(always)]
    pub fn set_bit_l_raw_val(&mut self, value: u8) {
        self.raw[3] = (self.raw[3] & 0xfe) | (value & 0x01);
    }
    /// Sets the value of `BIT_L`.
    #[inline(always)]
    pub fn set_bit_l(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[3] = (self.raw[3] & 0xfe) | (value & 0x01);
        Ok(())
    }
    /// Returns the value of `BIT_G`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_g(&self) -> bool {
        self.bit_g_raw_val() == 1
    }
    /// Returns the raw value of `BIT_G`.
    ///
    /// - Start bit: 23
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_g_raw_val(&self) -> u8 {
        self.raw[2] >> 7
    }
    /// Sets the raw value of `BIT_G`.
    #[inline(always)]
    pub fn set_bit_g_raw_val(&mut self, value: u8) {
        self.raw[2] = (self.raw[2] & 0x7f) | ((value << 7) & 0x80);
    }
    /// Sets the value of `BIT_G`.
    #[inline(always)]
    pub fn set_bit_g(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[2] = (self.raw[2] & 0x7f) | ((value << 7) & 0x80);
        Ok(())
    }
    /// Returns the value of `BIT_C`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_c(&self) -> bool {
        self.bit_c_raw_val() == 1
    }
    /// Returns the raw value of `BIT_C`.
    ///
    /// - Start bit: 19
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_c_raw_val(&self) -> u8 {
        (self.raw[2] >> 3) & 0x01
    }
    /// Sets the raw value of `BIT_C`.
    #[inline(always)]
    pub fn set_bit_c_raw_val(&mut self, value: u8) {
        self.raw[2] = (self.raw[2] & 0xf7) | ((value << 3) & 0x08);
    }
    /// Sets the value of `BIT_C`.
    #[inline(always)]
    pub fn set_bit_c(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[2] = (self.raw[2] & 0xf7) | ((value << 3) & 0x08);
        Ok(())
    }
    /// Returns the value of `BIT_J`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_j(&self) -> bool {
        self.bit_j_raw_val() == 1
    }
    /// Returns the raw value of `BIT_J`.
    ///
    /// - Start bit: 18
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_j_raw_val(&self) -> u8 {
        (self.raw[2] >> 2) & 0x01
    }
    /// Sets the raw value of `BIT_J`.
    #[inline(always)]
    pub fn set_bit_j_raw_val(&mut self, value: u8) {
        self.raw[2] = (self.raw[2] & 0xfb) | ((value << 2) & 0x04);
    }
    /// Sets the value of `BIT_J`.
    #[inline(always)]
    pub fn set_bit_j(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[2] = (self.raw[2] & 0xfb) | ((value << 2) & 0x04);
        Ok(())
    }
}
/// Message3
///
/// - Extended ID: 1193048 (0x123458)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct Message3 {
    raw: [u8; 8],
}
impl Message3 {
    pub const MESSAGE_ID: embedded_can::Id = Id::Extended(
        ExtendedId::new(0x123458).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const MULTIPLEXOR_MIN: u8 = 0_u8;
    pub const MULTIPLEXOR_MAX: u8 = 63_u8;
    /// Constructs a new `Message3` message from values.
    pub fn new(multiplexor: u8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_multiplexor(multiplexor)?;
        Ok(res)
    }
    /// Returns the raw `Message3` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the raw value of `Multiplexor`.
    ///
    /// - Start bit: 2
    /// - Signal size: 6 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn multiplexor_raw_val(&self) -> u8 {
        self.raw[0] >> 2
    }
    /// Sets the raw value of `Multiplexor`.
    #[allow(dead_code)]
    #[inline(always)]
    fn set_multiplexor_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0x03) | ((value << 2) & 0xfc);
    }
    /// Selects the active multiplexed sub-message for `Multiplexor`.
    pub fn multiplexor_multiplexed(&self) -> Result<Message3MultiplexorIndex, CanError> {
        match self.multiplexor_raw_val() {
            8 => {
                Ok(
                    Message3MultiplexorIndex::M8(Message3MultiplexorM8 {
                        raw: self.raw,
                    }),
                )
            }
            index => {
                Err(CanError::InvalidMultiplexor {
                    message_id: Message3::MESSAGE_ID,
                    multiplexor: index.into(),
                })
            }
        }
    }
    /// Sets the value of `Multiplexor`.
    #[inline(always)]
    fn set_multiplexor(&mut self, value: u8) -> Result<(), CanError> {
        if !(0..=63).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Message3::MESSAGE_ID,
                signal: Some("Multiplexor"),
            });
        }
        self.raw[0] = (self.raw[0] & 0x03) | ((value << 2) & 0xfc);
        Ok(())
    }
    /// Sets the raw value of `Multiplexor` to 8, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m8(&mut self, value: Message3MultiplexorM8) -> Result<(), CanError> {
        self.raw[2] = (self.raw[2] & 0x73) | (value.raw[2] & 0x8c);
        self.raw[3] = (self.raw[3] & 0xfe) | (value.raw[3] & 0x01);
        self.set_multiplexor_raw_val(8);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for Message3 {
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
impl embedded_can::Frame for Message3 {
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
/// Defined values for multiplexed signal Message3
#[derive(Clone, Copy)]
pub enum Message3MultiplexorIndex {
    M8(Message3MultiplexorM8),
}
#[derive(Clone, Copy)]
pub struct Message3MultiplexorM8 {
    raw: [u8; 8],
}
impl Default for Message3MultiplexorM8 {
    fn default() -> Self {
        Self::new()
    }
}
impl Message3MultiplexorM8 {
    pub fn new() -> Self {
        Self { raw: [0x00; 8] }
    }
    /// Returns the value of `BIT_L`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_l(&self) -> bool {
        self.bit_l_raw_val() == 1
    }
    /// Returns the raw value of `BIT_L`.
    ///
    /// - Start bit: 24
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_l_raw_val(&self) -> u8 {
        self.raw[3] & 0x01
    }
    /// Sets the raw value of `BIT_L`.
    #[inline(always)]
    pub fn set_bit_l_raw_val(&mut self, value: u8) {
        self.raw[3] = (self.raw[3] & 0xfe) | (value & 0x01);
    }
    /// Sets the value of `BIT_L`.
    #[inline(always)]
    pub fn set_bit_l(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[3] = (self.raw[3] & 0xfe) | (value & 0x01);
        Ok(())
    }
    /// Returns the value of `BIT_G`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_g(&self) -> bool {
        self.bit_g_raw_val() == 1
    }
    /// Returns the raw value of `BIT_G`.
    ///
    /// - Start bit: 23
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_g_raw_val(&self) -> u8 {
        self.raw[2] >> 7
    }
    /// Sets the raw value of `BIT_G`.
    #[inline(always)]
    pub fn set_bit_g_raw_val(&mut self, value: u8) {
        self.raw[2] = (self.raw[2] & 0x7f) | ((value << 7) & 0x80);
    }
    /// Sets the value of `BIT_G`.
    #[inline(always)]
    pub fn set_bit_g(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[2] = (self.raw[2] & 0x7f) | ((value << 7) & 0x80);
        Ok(())
    }
    /// Returns the value of `BIT_C`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_c(&self) -> bool {
        self.bit_c_raw_val() == 1
    }
    /// Returns the raw value of `BIT_C`.
    ///
    /// - Start bit: 19
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_c_raw_val(&self) -> u8 {
        (self.raw[2] >> 3) & 0x01
    }
    /// Sets the raw value of `BIT_C`.
    #[inline(always)]
    pub fn set_bit_c_raw_val(&mut self, value: u8) {
        self.raw[2] = (self.raw[2] & 0xf7) | ((value << 3) & 0x08);
    }
    /// Sets the value of `BIT_C`.
    #[inline(always)]
    pub fn set_bit_c(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[2] = (self.raw[2] & 0xf7) | ((value << 3) & 0x08);
        Ok(())
    }
    /// Returns the value of `BIT_J`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn bit_j(&self) -> bool {
        self.bit_j_raw_val() == 1
    }
    /// Returns the raw value of `BIT_J`.
    ///
    /// - Start bit: 18
    /// - Signal size: 1 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn bit_j_raw_val(&self) -> u8 {
        (self.raw[2] >> 2) & 0x01
    }
    /// Sets the raw value of `BIT_J`.
    #[inline(always)]
    pub fn set_bit_j_raw_val(&mut self, value: u8) {
        self.raw[2] = (self.raw[2] & 0xfb) | ((value << 2) & 0x04);
    }
    /// Sets the value of `BIT_J`.
    #[inline(always)]
    pub fn set_bit_j(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[2] = (self.raw[2] & 0xfb) | ((value << 2) & 0x04);
        Ok(())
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
