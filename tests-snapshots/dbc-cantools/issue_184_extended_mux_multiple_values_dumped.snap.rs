/// The name of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_NAME: &str = "issue_184_extended_mux_multiple_values_dumped";
/// The version of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_VERSION: &str = "";
#[allow(unused_imports)]
use embedded_can::{Id, StandardId, ExtendedId};
/// All messages
#[derive(Clone, Copy)]
pub enum Messages {
    /// ext_MUX_multiple_values
    ExtMuxMultipleValues(ExtMuxMultipleValues),
}
impl Messages {
    /// Read message from CAN frame
    #[inline(never)]
    pub fn from_can_message(id: Id, payload: &[u8]) -> Result<Self, CanError> {
        let res = match id {
            ExtMuxMultipleValues::MESSAGE_ID => {
                Messages::ExtMuxMultipleValues(ExtMuxMultipleValues::try_from(payload)?)
            }
            id => return Err(CanError::UnknownMessageId(id)),
        };
        Ok(res)
    }
}
/// ext_MUX_multiple_values
///
/// - Extended ID: 1 (0x1)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct ExtMuxMultipleValues {
    raw: [u8; 8],
}
impl ExtMuxMultipleValues {
    pub const MESSAGE_ID: embedded_can::Id = Id::Extended(ExtendedId::new(0x1).unwrap());
    pub const MESSAGE_SIZE: usize = 8;
    pub const MUXED_0_3_4_5_MIN: i8 = -128_i8;
    pub const MUXED_0_3_4_5_MAX: i8 = 127_i8;
    pub const MUXED_1_MIN: i8 = -128_i8;
    pub const MUXED_1_MAX: i8 = 127_i8;
    pub const MUXED_2_MIN: i8 = -128_i8;
    pub const MUXED_2_MAX: i8 = 127_i8;
    pub const MUX_MIN: i8 = -128_i8;
    pub const MUX_MAX: i8 = 127_i8;
    /// Constructs a new `ext_MUX_multiple_values` message from values.
    pub fn new(mux: i8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_mux(mux)?;
        Ok(res)
    }
    /// Returns the raw `ext_MUX_multiple_values` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the raw value of `MUX`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn mux_raw_val(&self) -> i8 {
        self.raw[0].cast_signed()
    }
    /// Sets the raw value of `MUX`.
    #[allow(dead_code)]
    #[inline(always)]
    fn set_mux_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value;
    }
    /// Selects the active multiplexed sub-message for `MUX`.
    pub fn mux_multiplexed(&self) -> Result<ExtMuxMultipleValuesMuxIndex, CanError> {
        match self.mux_raw_val() {
            0 => {
                Ok(
                    ExtMuxMultipleValuesMuxIndex::M0(ExtMuxMultipleValuesMuxM0 {
                        raw: self.raw,
                    }),
                )
            }
            1 => {
                Ok(
                    ExtMuxMultipleValuesMuxIndex::M1(ExtMuxMultipleValuesMuxM1 {
                        raw: self.raw,
                    }),
                )
            }
            2 => {
                Ok(
                    ExtMuxMultipleValuesMuxIndex::M2(ExtMuxMultipleValuesMuxM2 {
                        raw: self.raw,
                    }),
                )
            }
            3 => {
                Ok(
                    ExtMuxMultipleValuesMuxIndex::M3(ExtMuxMultipleValuesMuxM3 {
                        raw: self.raw,
                    }),
                )
            }
            4 => {
                Ok(
                    ExtMuxMultipleValuesMuxIndex::M4(ExtMuxMultipleValuesMuxM4 {
                        raw: self.raw,
                    }),
                )
            }
            5 => {
                Ok(
                    ExtMuxMultipleValuesMuxIndex::M5(ExtMuxMultipleValuesMuxM5 {
                        raw: self.raw,
                    }),
                )
            }
            index => {
                Err(CanError::InvalidMultiplexor {
                    message_id: ExtMuxMultipleValues::MESSAGE_ID,
                    multiplexor: index.into(),
                })
            }
        }
    }
    /// Sets the value of `MUX`.
    #[inline(always)]
    fn set_mux(&mut self, value: i8) -> Result<(), CanError> {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value;
        Ok(())
    }
    /// Sets the raw value of `MUX` to 0, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m0(&mut self, value: ExtMuxMultipleValuesMuxM0) -> Result<(), CanError> {
        self.raw[1] = value.raw[1];
        self.set_mux_raw_val(0);
        Ok(())
    }
    /// Sets the raw value of `MUX` to 1, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m1(&mut self, value: ExtMuxMultipleValuesMuxM1) -> Result<(), CanError> {
        self.raw[1] = value.raw[1];
        self.set_mux_raw_val(1);
        Ok(())
    }
    /// Sets the raw value of `MUX` to 2, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m2(&mut self, value: ExtMuxMultipleValuesMuxM2) -> Result<(), CanError> {
        self.raw[1] = value.raw[1];
        self.set_mux_raw_val(2);
        Ok(())
    }
    /// Sets the raw value of `MUX` to 3, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m3(&mut self, value: ExtMuxMultipleValuesMuxM3) -> Result<(), CanError> {
        self.raw[1] = value.raw[1];
        self.set_mux_raw_val(3);
        Ok(())
    }
    /// Sets the raw value of `MUX` to 4, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m4(&mut self, value: ExtMuxMultipleValuesMuxM4) -> Result<(), CanError> {
        self.raw[1] = value.raw[1];
        self.set_mux_raw_val(4);
        Ok(())
    }
    /// Sets the raw value of `MUX` to 5, and replaces all multiplexed signals with the
    /// contents of `value`, including the ones that were not set there. Other signals are only changed
    /// if they overlap with them.
    #[inline(always)]
    pub fn set_m5(&mut self, value: ExtMuxMultipleValuesMuxM5) -> Result<(), CanError> {
        self.raw[1] = value.raw[1];
        self.set_mux_raw_val(5);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for ExtMuxMultipleValues {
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
impl embedded_can::Frame for ExtMuxMultipleValues {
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
/// Defined values for multiplexed signal ext_MUX_multiple_values
#[derive(Clone, Copy)]
pub enum ExtMuxMultipleValuesMuxIndex {
    M0(ExtMuxMultipleValuesMuxM0),
    M1(ExtMuxMultipleValuesMuxM1),
    M2(ExtMuxMultipleValuesMuxM2),
    M3(ExtMuxMultipleValuesMuxM3),
    M4(ExtMuxMultipleValuesMuxM4),
    M5(ExtMuxMultipleValuesMuxM5),
}
#[derive(Clone, Copy)]
pub struct ExtMuxMultipleValuesMuxM0 {
    raw: [u8; 8],
}
impl Default for ExtMuxMultipleValuesMuxM0 {
    fn default() -> Self {
        Self::new()
    }
}
impl ExtMuxMultipleValuesMuxM0 {
    pub fn new() -> Self {
        Self { raw: [0x00; 8] }
    }
    /// Returns the value of `muxed_0_3_4_5`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn muxed_0_3_4_5(&self) -> i8 {
        self.muxed_0_3_4_5_raw_val()
    }
    /// Returns the raw value of `muxed_0_3_4_5`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn muxed_0_3_4_5_raw_val(&self) -> i8 {
        self.raw[1].cast_signed()
    }
    /// Sets the raw value of `muxed_0_3_4_5`.
    #[inline(always)]
    pub fn set_muxed_0_3_4_5_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[1] = value;
    }
    /// Sets the value of `muxed_0_3_4_5`.
    #[inline(always)]
    pub fn set_muxed_0_3_4_5(&mut self, value: i8) -> Result<(), CanError> {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[1] = value;
        Ok(())
    }
}
#[derive(Clone, Copy)]
pub struct ExtMuxMultipleValuesMuxM1 {
    raw: [u8; 8],
}
impl Default for ExtMuxMultipleValuesMuxM1 {
    fn default() -> Self {
        Self::new()
    }
}
impl ExtMuxMultipleValuesMuxM1 {
    pub fn new() -> Self {
        Self { raw: [0x00; 8] }
    }
    /// Returns the value of `muxed_1`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn muxed_1(&self) -> i8 {
        self.muxed_1_raw_val()
    }
    /// Returns the raw value of `muxed_1`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn muxed_1_raw_val(&self) -> i8 {
        self.raw[1].cast_signed()
    }
    /// Sets the raw value of `muxed_1`.
    #[inline(always)]
    pub fn set_muxed_1_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[1] = value;
    }
    /// Sets the value of `muxed_1`.
    #[inline(always)]
    pub fn set_muxed_1(&mut self, value: i8) -> Result<(), CanError> {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[1] = value;
        Ok(())
    }
}
#[derive(Clone, Copy)]
pub struct ExtMuxMultipleValuesMuxM2 {
    raw: [u8; 8],
}
impl Default for ExtMuxMultipleValuesMuxM2 {
    fn default() -> Self {
        Self::new()
    }
}
impl ExtMuxMultipleValuesMuxM2 {
    pub fn new() -> Self {
        Self { raw: [0x00; 8] }
    }
    /// Returns the value of `muxed_2`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn muxed_2(&self) -> i8 {
        self.muxed_2_raw_val()
    }
    /// Returns the raw value of `muxed_2`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn muxed_2_raw_val(&self) -> i8 {
        self.raw[1].cast_signed()
    }
    /// Sets the raw value of `muxed_2`.
    #[inline(always)]
    pub fn set_muxed_2_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[1] = value;
    }
    /// Sets the value of `muxed_2`.
    #[inline(always)]
    pub fn set_muxed_2(&mut self, value: i8) -> Result<(), CanError> {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[1] = value;
        Ok(())
    }
}
#[derive(Clone, Copy)]
pub struct ExtMuxMultipleValuesMuxM3 {
    raw: [u8; 8],
}
impl Default for ExtMuxMultipleValuesMuxM3 {
    fn default() -> Self {
        Self::new()
    }
}
impl ExtMuxMultipleValuesMuxM3 {
    pub fn new() -> Self {
        Self { raw: [0x00; 8] }
    }
    /// Returns the value of `muxed_0_3_4_5`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn muxed_0_3_4_5(&self) -> i8 {
        self.muxed_0_3_4_5_raw_val()
    }
    /// Returns the raw value of `muxed_0_3_4_5`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn muxed_0_3_4_5_raw_val(&self) -> i8 {
        self.raw[1].cast_signed()
    }
    /// Sets the raw value of `muxed_0_3_4_5`.
    #[inline(always)]
    pub fn set_muxed_0_3_4_5_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[1] = value;
    }
    /// Sets the value of `muxed_0_3_4_5`.
    #[inline(always)]
    pub fn set_muxed_0_3_4_5(&mut self, value: i8) -> Result<(), CanError> {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[1] = value;
        Ok(())
    }
}
#[derive(Clone, Copy)]
pub struct ExtMuxMultipleValuesMuxM4 {
    raw: [u8; 8],
}
impl Default for ExtMuxMultipleValuesMuxM4 {
    fn default() -> Self {
        Self::new()
    }
}
impl ExtMuxMultipleValuesMuxM4 {
    pub fn new() -> Self {
        Self { raw: [0x00; 8] }
    }
    /// Returns the value of `muxed_0_3_4_5`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn muxed_0_3_4_5(&self) -> i8 {
        self.muxed_0_3_4_5_raw_val()
    }
    /// Returns the raw value of `muxed_0_3_4_5`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn muxed_0_3_4_5_raw_val(&self) -> i8 {
        self.raw[1].cast_signed()
    }
    /// Sets the raw value of `muxed_0_3_4_5`.
    #[inline(always)]
    pub fn set_muxed_0_3_4_5_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[1] = value;
    }
    /// Sets the value of `muxed_0_3_4_5`.
    #[inline(always)]
    pub fn set_muxed_0_3_4_5(&mut self, value: i8) -> Result<(), CanError> {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[1] = value;
        Ok(())
    }
}
#[derive(Clone, Copy)]
pub struct ExtMuxMultipleValuesMuxM5 {
    raw: [u8; 8],
}
impl Default for ExtMuxMultipleValuesMuxM5 {
    fn default() -> Self {
        Self::new()
    }
}
impl ExtMuxMultipleValuesMuxM5 {
    pub fn new() -> Self {
        Self { raw: [0x00; 8] }
    }
    /// Returns the value of `muxed_0_3_4_5`.
    ///
    /// - Min/Max: Not specified
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn muxed_0_3_4_5(&self) -> i8 {
        self.muxed_0_3_4_5_raw_val()
    }
    /// Returns the raw value of `muxed_0_3_4_5`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn muxed_0_3_4_5_raw_val(&self) -> i8 {
        self.raw[1].cast_signed()
    }
    /// Sets the raw value of `muxed_0_3_4_5`.
    #[inline(always)]
    pub fn set_muxed_0_3_4_5_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[1] = value;
    }
    /// Sets the value of `muxed_0_3_4_5`.
    #[inline(always)]
    pub fn set_muxed_0_3_4_5(&mut self, value: i8) -> Result<(), CanError> {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[1] = value;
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
