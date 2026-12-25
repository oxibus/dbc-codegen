/// The name of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_NAME: &str = "bug_dbc-codegen_98";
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
    /// Test_input
    TestInput(TestInput),
    /// Test_output
    TestOutput(TestOutput),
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
            TestInput::MESSAGE_ID => Messages::TestInput(TestInput::try_from(payload)?),
            TestOutput::MESSAGE_ID => {
                Messages::TestOutput(TestOutput::try_from(payload)?)
            }
            id => return Err(CanError::UnknownMessageId(id)),
        };
        Ok(res)
    }
}
/// Test_input
///
/// - Standard ID: 0 (0x0)
/// - Size: 8 bytes
#[allow(clippy::pedantic)]
#[derive(Clone, Copy)]
pub struct TestInput {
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
impl TestInput {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(StandardId::new(0x0).unwrap());
    pub const MESSAGE_SIZE: usize = 8;
    pub const TEST_INPUT_MUX_MIN: u8 = 0_u8;
    pub const TEST_INPUT_MUX_MAX: u8 = 0_u8;
    pub const VAR1_MIN: u16 = 0_u16;
    pub const VAR1_MAX: u16 = 65535_u16;
    pub const VAR2_MIN: u16 = 0_u16;
    pub const VAR2_MAX: u16 = 65535_u16;
    pub const VAR3_MIN: u16 = 0_u16;
    pub const VAR3_MAX: u16 = 65535_u16;
    pub const VAR4_MIN: u16 = 0_u16;
    pub const VAR4_MAX: u16 = 65535_u16;
    /// Constructs a new `Test_input` message from values.
    pub fn new(test_input_mux: u8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_test_input_mux(test_input_mux)?;
        Ok(res)
    }
    /// Returns the raw `Test_input` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the raw value of `Test_input_Mux`.
    ///
    /// - Start bit: 56
    /// - Signal size: 4 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn test_input_mux_raw_val(&self) -> u8 {
        self.raw[7] & 0x0f
    }
    /// Sets the raw value of `Test_input_Mux`.
    #[allow(dead_code)]
    #[inline(always)]
    fn set_test_input_mux_raw_val(&mut self, value: u8) {
        self.raw[7] = (self.raw[7] & 0xf0) | (value & 0x0f);
    }
    /// Selects the active multiplexed sub-message for `Test_input_Mux`.
    pub fn test_input_mux_multiplexed(
        &mut self,
    ) -> Result<TestInputTestInputMuxIndex, CanError> {
        match self.test_input_mux_raw_val() {
            0 => {
                Ok(
                    TestInputTestInputMuxIndex::M0(TestInputTestInputMuxM0 {
                        raw: self.raw,
                    }),
                )
            }
            1 => {
                Ok(
                    TestInputTestInputMuxIndex::M1(TestInputTestInputMuxM1 {
                        raw: self.raw,
                    }),
                )
            }
            2 => {
                Ok(
                    TestInputTestInputMuxIndex::M2(TestInputTestInputMuxM2 {
                        raw: self.raw,
                    }),
                )
            }
            3 => {
                Ok(
                    TestInputTestInputMuxIndex::M3(TestInputTestInputMuxM3 {
                        raw: self.raw,
                    }),
                )
            }
            multiplexor => {
                Err(CanError::InvalidMultiplexor {
                    message_id: TestInput::MESSAGE_ID,
                    multiplexor: multiplexor.into(),
                })
            }
        }
    }
    /// Sets the value of `Test_input_Mux`.
    #[inline(always)]
    fn set_test_input_mux(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: TestInput::MESSAGE_ID,
            });
        }
        self.raw[7] = (self.raw[7] & 0xf0) | (value & 0x0f);
        Ok(())
    }
    /// Sets the value of `Test_input_Mux`.
    #[inline(always)]
    pub fn set_m0(&mut self, value: TestInputTestInputMuxM0) -> Result<(), CanError> {
        for (dst, src) in self.raw.iter_mut().zip(value.raw.iter()) {
            *dst |= *src;
        }
        self.set_test_input_mux(0)?;
        Ok(())
    }
    /// Sets the value of `Test_input_Mux`.
    #[inline(always)]
    pub fn set_m1(&mut self, value: TestInputTestInputMuxM1) -> Result<(), CanError> {
        for (dst, src) in self.raw.iter_mut().zip(value.raw.iter()) {
            *dst |= *src;
        }
        self.set_test_input_mux(1)?;
        Ok(())
    }
    /// Sets the value of `Test_input_Mux`.
    #[inline(always)]
    pub fn set_m2(&mut self, value: TestInputTestInputMuxM2) -> Result<(), CanError> {
        for (dst, src) in self.raw.iter_mut().zip(value.raw.iter()) {
            *dst |= *src;
        }
        self.set_test_input_mux(2)?;
        Ok(())
    }
    /// Sets the value of `Test_input_Mux`.
    #[inline(always)]
    pub fn set_m3(&mut self, value: TestInputTestInputMuxM3) -> Result<(), CanError> {
        for (dst, src) in self.raw.iter_mut().zip(value.raw.iter()) {
            *dst |= *src;
        }
        self.set_test_input_mux(3)?;
        Ok(())
    }
}
#[allow(clippy::pedantic)]
impl core::convert::TryFrom<&[u8]> for TestInput {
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
impl embedded_can::Frame for TestInput {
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
/// Defined values for Test_input_Mux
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
pub enum TestInputTestInputMux {
    Multiplexer1,
    Multiplexer2,
    Multiplexer3,
    Multiplexer4,
    _Other(u8),
}
#[allow(clippy::pedantic)]
impl From<TestInputTestInputMux> for u8 {
    fn from(val: TestInputTestInputMux) -> u8 {
        match val {
            TestInputTestInputMux::Multiplexer1 => 0,
            TestInputTestInputMux::Multiplexer2 => 1,
            TestInputTestInputMux::Multiplexer3 => 2,
            TestInputTestInputMux::Multiplexer4 => 3,
            TestInputTestInputMux::_Other(x) => x,
        }
    }
}
/// Defined values for multiplexed signal Test_input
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
pub enum TestInputTestInputMuxIndex {
    M0(TestInputTestInputMuxM0),
    M1(TestInputTestInputMuxM1),
    M2(TestInputTestInputMuxM2),
    M3(TestInputTestInputMuxM3),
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
#[derive(Default)]
pub struct TestInputTestInputMuxM0 {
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
impl TestInputTestInputMuxM0 {
    pub fn new() -> Self {
        Self { raw: [0u8; 8] }
    }
    /// Returns the value of `Var1`.
    ///
    /// - Min: 0
    /// - Max: 65535
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn var1(&self) -> u16 {
        self.var1_raw_val()
    }
    /// Returns the raw value of `Var1`.
    ///
    /// - Start bit: 0
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn var1_raw_val(&self) -> u16 {
        u16::from(self.raw[0]) | (u16::from(self.raw[1]) << 8)
    }
    /// Sets the raw value of `Var1`.
    #[inline(always)]
    pub fn set_var1_raw_val(&mut self, value: u16) {
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `Var1`.
    #[inline(always)]
    pub fn set_var1(&mut self, value: u16) -> Result<(), CanError> {
        if value < 0_u16 || 65535_u16 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: TestInput::MESSAGE_ID,
            });
        }
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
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
#[derive(Default)]
pub struct TestInputTestInputMuxM1 {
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
impl TestInputTestInputMuxM1 {
    pub fn new() -> Self {
        Self { raw: [0u8; 8] }
    }
    /// Returns the value of `Var2`.
    ///
    /// - Min: 0
    /// - Max: 65535
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn var2(&self) -> u16 {
        self.var2_raw_val()
    }
    /// Returns the raw value of `Var2`.
    ///
    /// - Start bit: 0
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn var2_raw_val(&self) -> u16 {
        u16::from(self.raw[0]) | (u16::from(self.raw[1]) << 8)
    }
    /// Sets the raw value of `Var2`.
    #[inline(always)]
    pub fn set_var2_raw_val(&mut self, value: u16) {
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `Var2`.
    #[inline(always)]
    pub fn set_var2(&mut self, value: u16) -> Result<(), CanError> {
        if value < 0_u16 || 65535_u16 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: TestInput::MESSAGE_ID,
            });
        }
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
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
#[derive(Default)]
pub struct TestInputTestInputMuxM2 {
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
impl TestInputTestInputMuxM2 {
    pub fn new() -> Self {
        Self { raw: [0u8; 8] }
    }
    /// Returns the value of `Var3`.
    ///
    /// - Min: 0
    /// - Max: 65535
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn var3(&self) -> u16 {
        self.var3_raw_val()
    }
    /// Returns the raw value of `Var3`.
    ///
    /// - Start bit: 0
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn var3_raw_val(&self) -> u16 {
        u16::from(self.raw[0]) | (u16::from(self.raw[1]) << 8)
    }
    /// Sets the raw value of `Var3`.
    #[inline(always)]
    pub fn set_var3_raw_val(&mut self, value: u16) {
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `Var3`.
    #[inline(always)]
    pub fn set_var3(&mut self, value: u16) -> Result<(), CanError> {
        if value < 0_u16 || 65535_u16 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: TestInput::MESSAGE_ID,
            });
        }
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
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
#[derive(Default)]
pub struct TestInputTestInputMuxM3 {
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
impl TestInputTestInputMuxM3 {
    pub fn new() -> Self {
        Self { raw: [0u8; 8] }
    }
    /// Returns the value of `Var4`.
    ///
    /// - Min: 0
    /// - Max: 65535
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn var4(&self) -> u16 {
        self.var4_raw_val()
    }
    /// Returns the raw value of `Var4`.
    ///
    /// - Start bit: 0
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn var4_raw_val(&self) -> u16 {
        u16::from(self.raw[0]) | (u16::from(self.raw[1]) << 8)
    }
    /// Sets the raw value of `Var4`.
    #[inline(always)]
    pub fn set_var4_raw_val(&mut self, value: u16) {
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `Var4`.
    #[inline(always)]
    pub fn set_var4(&mut self, value: u16) -> Result<(), CanError> {
        if value < 0_u16 || 65535_u16 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: TestInput::MESSAGE_ID,
            });
        }
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
/// Test_output
///
/// - Standard ID: 1 (0x1)
/// - Size: 8 bytes
#[allow(clippy::pedantic)]
#[derive(Clone, Copy)]
pub struct TestOutput {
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
impl TestOutput {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(StandardId::new(0x1).unwrap());
    pub const MESSAGE_SIZE: usize = 8;
    pub const TEST_OUTPUT_MUX_MIN: u8 = 0_u8;
    pub const TEST_OUTPUT_MUX_MAX: u8 = 0_u8;
    pub const VAR5_MIN: u16 = 0_u16;
    pub const VAR5_MAX: u16 = 65535_u16;
    pub const VAR6_MIN: u16 = 0_u16;
    pub const VAR6_MAX: u16 = 65535_u16;
    pub const VAR7_MIN: u16 = 0_u16;
    pub const VAR7_MAX: u16 = 65535_u16;
    pub const VAR8_MIN: u16 = 0_u16;
    pub const VAR8_MAX: u16 = 65535_u16;
    /// Constructs a new `Test_output` message from values.
    pub fn new(test_output_mux: u8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_test_output_mux(test_output_mux)?;
        Ok(res)
    }
    /// Returns the raw `Test_output` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the raw value of `Test_output_Mux`.
    ///
    /// - Start bit: 56
    /// - Signal size: 4 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn test_output_mux_raw_val(&self) -> u8 {
        self.raw[7] & 0x0f
    }
    /// Sets the raw value of `Test_output_Mux`.
    #[allow(dead_code)]
    #[inline(always)]
    fn set_test_output_mux_raw_val(&mut self, value: u8) {
        self.raw[7] = (self.raw[7] & 0xf0) | (value & 0x0f);
    }
    /// Selects the active multiplexed sub-message for `Test_output_Mux`.
    pub fn test_output_mux_multiplexed(
        &mut self,
    ) -> Result<TestOutputTestOutputMuxIndex, CanError> {
        match self.test_output_mux_raw_val() {
            0 => {
                Ok(
                    TestOutputTestOutputMuxIndex::M0(TestOutputTestOutputMuxM0 {
                        raw: self.raw,
                    }),
                )
            }
            1 => {
                Ok(
                    TestOutputTestOutputMuxIndex::M1(TestOutputTestOutputMuxM1 {
                        raw: self.raw,
                    }),
                )
            }
            2 => {
                Ok(
                    TestOutputTestOutputMuxIndex::M2(TestOutputTestOutputMuxM2 {
                        raw: self.raw,
                    }),
                )
            }
            3 => {
                Ok(
                    TestOutputTestOutputMuxIndex::M3(TestOutputTestOutputMuxM3 {
                        raw: self.raw,
                    }),
                )
            }
            multiplexor => {
                Err(CanError::InvalidMultiplexor {
                    message_id: TestOutput::MESSAGE_ID,
                    multiplexor: multiplexor.into(),
                })
            }
        }
    }
    /// Sets the value of `Test_output_Mux`.
    #[inline(always)]
    fn set_test_output_mux(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: TestOutput::MESSAGE_ID,
            });
        }
        self.raw[7] = (self.raw[7] & 0xf0) | (value & 0x0f);
        Ok(())
    }
    /// Sets the value of `Test_output_Mux`.
    #[inline(always)]
    pub fn set_m0(&mut self, value: TestOutputTestOutputMuxM0) -> Result<(), CanError> {
        for (dst, src) in self.raw.iter_mut().zip(value.raw.iter()) {
            *dst |= *src;
        }
        self.set_test_output_mux(0)?;
        Ok(())
    }
    /// Sets the value of `Test_output_Mux`.
    #[inline(always)]
    pub fn set_m1(&mut self, value: TestOutputTestOutputMuxM1) -> Result<(), CanError> {
        for (dst, src) in self.raw.iter_mut().zip(value.raw.iter()) {
            *dst |= *src;
        }
        self.set_test_output_mux(1)?;
        Ok(())
    }
    /// Sets the value of `Test_output_Mux`.
    #[inline(always)]
    pub fn set_m2(&mut self, value: TestOutputTestOutputMuxM2) -> Result<(), CanError> {
        for (dst, src) in self.raw.iter_mut().zip(value.raw.iter()) {
            *dst |= *src;
        }
        self.set_test_output_mux(2)?;
        Ok(())
    }
    /// Sets the value of `Test_output_Mux`.
    #[inline(always)]
    pub fn set_m3(&mut self, value: TestOutputTestOutputMuxM3) -> Result<(), CanError> {
        for (dst, src) in self.raw.iter_mut().zip(value.raw.iter()) {
            *dst |= *src;
        }
        self.set_test_output_mux(3)?;
        Ok(())
    }
}
#[allow(clippy::pedantic)]
impl core::convert::TryFrom<&[u8]> for TestOutput {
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
impl embedded_can::Frame for TestOutput {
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
/// Defined values for Test_output_Mux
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
pub enum TestOutputTestOutputMux {
    Multiplexer1Out,
    Multiplexer2Out,
    Multiplexer3Out,
    Multiplexer4Out,
    _Other(u8),
}
#[allow(clippy::pedantic)]
impl From<TestOutputTestOutputMux> for u8 {
    fn from(val: TestOutputTestOutputMux) -> u8 {
        match val {
            TestOutputTestOutputMux::Multiplexer1Out => 0,
            TestOutputTestOutputMux::Multiplexer2Out => 1,
            TestOutputTestOutputMux::Multiplexer3Out => 2,
            TestOutputTestOutputMux::Multiplexer4Out => 3,
            TestOutputTestOutputMux::_Other(x) => x,
        }
    }
}
/// Defined values for multiplexed signal Test_output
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
pub enum TestOutputTestOutputMuxIndex {
    M0(TestOutputTestOutputMuxM0),
    M1(TestOutputTestOutputMuxM1),
    M2(TestOutputTestOutputMuxM2),
    M3(TestOutputTestOutputMuxM3),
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
#[derive(Default)]
pub struct TestOutputTestOutputMuxM0 {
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
impl TestOutputTestOutputMuxM0 {
    pub fn new() -> Self {
        Self { raw: [0u8; 8] }
    }
    /// Returns the value of `Var5`.
    ///
    /// - Min: 0
    /// - Max: 65535
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn var5(&self) -> u16 {
        self.var5_raw_val()
    }
    /// Returns the raw value of `Var5`.
    ///
    /// - Start bit: 0
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn var5_raw_val(&self) -> u16 {
        u16::from(self.raw[0]) | (u16::from(self.raw[1]) << 8)
    }
    /// Sets the raw value of `Var5`.
    #[inline(always)]
    pub fn set_var5_raw_val(&mut self, value: u16) {
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `Var5`.
    #[inline(always)]
    pub fn set_var5(&mut self, value: u16) -> Result<(), CanError> {
        if value < 0_u16 || 65535_u16 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: TestOutput::MESSAGE_ID,
            });
        }
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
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
#[derive(Default)]
pub struct TestOutputTestOutputMuxM1 {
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
impl TestOutputTestOutputMuxM1 {
    pub fn new() -> Self {
        Self { raw: [0u8; 8] }
    }
    /// Returns the value of `Var6`.
    ///
    /// - Min: 0
    /// - Max: 65535
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn var6(&self) -> u16 {
        self.var6_raw_val()
    }
    /// Returns the raw value of `Var6`.
    ///
    /// - Start bit: 0
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn var6_raw_val(&self) -> u16 {
        u16::from(self.raw[0]) | (u16::from(self.raw[1]) << 8)
    }
    /// Sets the raw value of `Var6`.
    #[inline(always)]
    pub fn set_var6_raw_val(&mut self, value: u16) {
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `Var6`.
    #[inline(always)]
    pub fn set_var6(&mut self, value: u16) -> Result<(), CanError> {
        if value < 0_u16 || 65535_u16 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: TestOutput::MESSAGE_ID,
            });
        }
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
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
#[derive(Default)]
pub struct TestOutputTestOutputMuxM2 {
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
impl TestOutputTestOutputMuxM2 {
    pub fn new() -> Self {
        Self { raw: [0u8; 8] }
    }
    /// Returns the value of `Var7`.
    ///
    /// - Min: 0
    /// - Max: 65535
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn var7(&self) -> u16 {
        self.var7_raw_val()
    }
    /// Returns the raw value of `Var7`.
    ///
    /// - Start bit: 0
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn var7_raw_val(&self) -> u16 {
        u16::from(self.raw[0]) | (u16::from(self.raw[1]) << 8)
    }
    /// Sets the raw value of `Var7`.
    #[inline(always)]
    pub fn set_var7_raw_val(&mut self, value: u16) {
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `Var7`.
    #[inline(always)]
    pub fn set_var7(&mut self, value: u16) -> Result<(), CanError> {
        if value < 0_u16 || 65535_u16 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: TestOutput::MESSAGE_ID,
            });
        }
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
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
#[derive(Default)]
pub struct TestOutputTestOutputMuxM3 {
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
impl TestOutputTestOutputMuxM3 {
    pub fn new() -> Self {
        Self { raw: [0u8; 8] }
    }
    /// Returns the value of `Var8`.
    ///
    /// - Min: 0
    /// - Max: 65535
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn var8(&self) -> u16 {
        self.var8_raw_val()
    }
    /// Returns the raw value of `Var8`.
    ///
    /// - Start bit: 0
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn var8_raw_val(&self) -> u16 {
        u16::from(self.raw[0]) | (u16::from(self.raw[1]) << 8)
    }
    /// Sets the raw value of `Var8`.
    #[inline(always)]
    pub fn set_var8_raw_val(&mut self, value: u16) {
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `Var8`.
    #[inline(always)]
    pub fn set_var8(&mut self, value: u16) -> Result<(), CanError> {
        if value < 0_u16 || 65535_u16 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: TestOutput::MESSAGE_ID,
            });
        }
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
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
