/// The name of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_NAME: &str = "long_names_multiple_relations_dumped";
/// The version of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_VERSION: &str = "";
#[allow(unused_imports)]
use embedded_can::{Id, StandardId, ExtendedId};
/// All messages
#[derive(Clone, Copy)]
pub enum Messages {
    /// Msg_Long_Name_56789_123456789_12
    MsgLongName5678912345678912(MsgLongName5678912345678912),
    /// TX_twice
    TxTwice(TxTwice),
    /// RX_TX_1
    RxTx1(RxTx1),
    /// MSG_CASE_TEST
    MsgCaseTest(MsgCaseTest),
    /// msg_case_test_2
    MsgCaseTest2(MsgCaseTest2),
    /// Msg_with_value_table_sigs
    MsgWithValueTableSigs(MsgWithValueTableSigs),
    /// Msg_Long_Name_56789_1234567_0000
    MsgLongName5678912345670000(MsgLongName5678912345670000),
    /// Msg_Long_Name_56789_1234567_0001
    MsgLongName5678912345670001(MsgLongName5678912345670001),
}
impl Messages {
    /// Read message from CAN frame
    #[inline(never)]
    pub fn from_can_message(id: Id, payload: &[u8]) -> Result<Self, CanError> {
        let res = match id {
            MsgLongName5678912345678912::MESSAGE_ID => {
                Messages::MsgLongName5678912345678912(
                    MsgLongName5678912345678912::try_from(payload)?,
                )
            }
            TxTwice::MESSAGE_ID => Messages::TxTwice(TxTwice::try_from(payload)?),
            RxTx1::MESSAGE_ID => Messages::RxTx1(RxTx1::try_from(payload)?),
            MsgCaseTest::MESSAGE_ID => {
                Messages::MsgCaseTest(MsgCaseTest::try_from(payload)?)
            }
            MsgCaseTest2::MESSAGE_ID => {
                Messages::MsgCaseTest2(MsgCaseTest2::try_from(payload)?)
            }
            MsgWithValueTableSigs::MESSAGE_ID => {
                Messages::MsgWithValueTableSigs(
                    MsgWithValueTableSigs::try_from(payload)?,
                )
            }
            MsgLongName5678912345670000::MESSAGE_ID => {
                Messages::MsgLongName5678912345670000(
                    MsgLongName5678912345670000::try_from(payload)?,
                )
            }
            MsgLongName5678912345670001::MESSAGE_ID => {
                Messages::MsgLongName5678912345670001(
                    MsgLongName5678912345670001::try_from(payload)?,
                )
            }
            id => return Err(CanError::UnknownMessageId(id)),
        };
        Ok(res)
    }
}
/// Msg_Long_Name_56789_123456789_12
///
/// - Standard ID: 85 (0x55)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct MsgLongName5678912345678912 {
    raw: [u8; 8],
}
impl MsgLongName5678912345678912 {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x55).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const RX_TWICE_SHORT_MIN: i32 = 0_i32;
    pub const RX_TWICE_SHORT_MAX: i32 = 0_i32;
    pub const RX_TWICE_11111111111111111111111_MIN: i8 = 0_i8;
    pub const RX_TWICE_11111111111111111111111_MAX: i8 = 0_i8;
    pub const SIG_USED_TWICE_EFGH_ABCDEFGHI_AB_MIN: i8 = 0_i8;
    pub const SIG_USED_TWICE_EFGH_ABCDEFGHI_AB_MAX: i8 = 0_i8;
    /// Constructs a new `Msg_Long_Name_56789_123456789_12` message from values.
    pub fn new(
        rx_twice_short: i32,
        rx_twice_11111111111111111111111: i8,
        sig_used_twice_efgh_abcdefghi_ab: i8,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_rx_twice_short(rx_twice_short)?;
        res.set_rx_twice_11111111111111111111111(rx_twice_11111111111111111111111)?;
        res.set_sig_used_twice_efgh_abcdefghi_ab(sig_used_twice_efgh_abcdefghi_ab)?;
        Ok(res)
    }
    /// Returns the raw `Msg_Long_Name_56789_123456789_12` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `rx_twice_short`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn rx_twice_short(&self) -> i32 {
        self.rx_twice_short_raw_val()
    }
    /// Returns the raw value of `rx_twice_short`.
    ///
    /// - Start bit: 16
    /// - Signal size: 18 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn rx_twice_short_raw_val(&self) -> i32 {
        ((u32::from(self.raw[2]) | (u32::from(self.raw[3]) << 8)
            | (u32::from(self.raw[4] & 0x03) << 16))
            .cast_signed() << 14) >> 14
    }
    /// Sets the raw value of `rx_twice_short`.
    #[inline(always)]
    pub fn set_rx_twice_short_raw_val(&mut self, value: i32) {
        let value = u32::from_ne_bytes(value.to_ne_bytes());
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        self.raw[4] = (self.raw[4] & 0xfc) | ((value >> 16).to_le_bytes()[0] & 0x03);
    }
    /// Sets the value of `rx_twice_short`.
    #[inline(always)]
    pub fn set_rx_twice_short(&mut self, value: i32) -> Result<(), CanError> {
        if !(0_i32..=0_i32).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MsgLongName5678912345678912::MESSAGE_ID,
            });
        }
        let value = u32::from_ne_bytes(value.to_ne_bytes());
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        self.raw[4] = (self.raw[4] & 0xfc) | ((value >> 16).to_le_bytes()[0] & 0x03);
        Ok(())
    }
    /// Returns the value of `rx_twice_11111111111111111111111`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn rx_twice_11111111111111111111111(&self) -> i8 {
        self.rx_twice_11111111111111111111111_raw_val()
    }
    /// Returns the raw value of `rx_twice_11111111111111111111111`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn rx_twice_11111111111111111111111_raw_val(&self) -> i8 {
        self.raw[1].cast_signed()
    }
    /// Sets the raw value of `rx_twice_11111111111111111111111`.
    #[inline(always)]
    pub fn set_rx_twice_11111111111111111111111_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[1] = value;
    }
    /// Sets the value of `rx_twice_11111111111111111111111`.
    #[inline(always)]
    pub fn set_rx_twice_11111111111111111111111(
        &mut self,
        value: i8,
    ) -> Result<(), CanError> {
        if !(0_i8..=0_i8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MsgLongName5678912345678912::MESSAGE_ID,
            });
        }
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[1] = value;
        Ok(())
    }
    /// Returns the value of `Sig_used_twice_efgh_abcdefghi_ab`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn sig_used_twice_efgh_abcdefghi_ab(&self) -> i8 {
        self.sig_used_twice_efgh_abcdefghi_ab_raw_val()
    }
    /// Returns the raw value of `Sig_used_twice_efgh_abcdefghi_ab`.
    ///
    /// - Start bit: 0
    /// - Signal size: 6 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn sig_used_twice_efgh_abcdefghi_ab_raw_val(&self) -> i8 {
        ((self.raw[0] & 0x3f).cast_signed() << 2) >> 2
    }
    /// Sets the raw value of `Sig_used_twice_efgh_abcdefghi_ab`.
    #[inline(always)]
    pub fn set_sig_used_twice_efgh_abcdefghi_ab_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = (self.raw[0] & 0xc0) | (value & 0x3f);
    }
    /// Sets the value of `Sig_used_twice_efgh_abcdefghi_ab`.
    #[inline(always)]
    pub fn set_sig_used_twice_efgh_abcdefghi_ab(
        &mut self,
        value: i8,
    ) -> Result<(), CanError> {
        if !(0_i8..=0_i8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MsgLongName5678912345678912::MESSAGE_ID,
            });
        }
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = (self.raw[0] & 0xc0) | (value & 0x3f);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for MsgLongName5678912345678912 {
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
impl embedded_can::Frame for MsgLongName5678912345678912 {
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
/// TX_twice
///
/// - Standard ID: 6 (0x6)
/// - Size: 2 bytes
/// - Transmitter: Node_6789_123456789_123456789_12
#[derive(Clone, Copy)]
pub struct TxTwice {
    raw: [u8; 2],
}
impl TxTwice {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(StandardId::new(0x6).unwrap());
    pub const MESSAGE_SIZE: usize = 2;
    pub const RX_TWICE_LONG_YYYYYYYYYYYYYYYYYY_MIN: i8 = 0_i8;
    pub const RX_TWICE_LONG_YYYYYYYYYYYYYYYYYY_MAX: i8 = 0_i8;
    pub const RX_TWICE_SHORT_MIN: i8 = 0_i8;
    pub const RX_TWICE_SHORT_MAX: i8 = 0_i8;
    /// Constructs a new `TX_twice` message from values.
    pub fn new(
        rx_twice_long_yyyyyyyyyyyyyyyyyy: i8,
        rx_twice_short: i8,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 2] };
        res.set_rx_twice_long_yyyyyyyyyyyyyyyyyy(rx_twice_long_yyyyyyyyyyyyyyyyyy)?;
        res.set_rx_twice_short(rx_twice_short)?;
        Ok(res)
    }
    /// Returns the raw `TX_twice` message payload.
    pub fn raw(&self) -> &[u8; 2] {
        &self.raw
    }
    /// Returns the value of `rx_twice_long_yyyyyyyyyyyyyyyyyy`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Receiver_1, Receiver_2_zzzzzzzzzzzzzzzzzzzzz
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn rx_twice_long_yyyyyyyyyyyyyyyyyy(&self) -> i8 {
        self.rx_twice_long_yyyyyyyyyyyyyyyyyy_raw_val()
    }
    /// Returns the raw value of `rx_twice_long_yyyyyyyyyyyyyyyyyy`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn rx_twice_long_yyyyyyyyyyyyyyyyyy_raw_val(&self) -> i8 {
        self.raw[1].cast_signed()
    }
    /// Sets the raw value of `rx_twice_long_yyyyyyyyyyyyyyyyyy`.
    #[inline(always)]
    pub fn set_rx_twice_long_yyyyyyyyyyyyyyyyyy_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[1] = value;
    }
    /// Sets the value of `rx_twice_long_yyyyyyyyyyyyyyyyyy`.
    #[inline(always)]
    pub fn set_rx_twice_long_yyyyyyyyyyyyyyyyyy(
        &mut self,
        value: i8,
    ) -> Result<(), CanError> {
        if !(0_i8..=0_i8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: TxTwice::MESSAGE_ID,
            });
        }
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[1] = value;
        Ok(())
    }
    /// Returns the value of `rx_twice_short`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Receiver_2_zzzzzzzzzzzzzzzzzzzzz, Receiver_1
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn rx_twice_short(&self) -> i8 {
        self.rx_twice_short_raw_val()
    }
    /// Returns the raw value of `rx_twice_short`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn rx_twice_short_raw_val(&self) -> i8 {
        self.raw[0].cast_signed()
    }
    /// Sets the raw value of `rx_twice_short`.
    #[inline(always)]
    pub fn set_rx_twice_short_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value;
    }
    /// Sets the value of `rx_twice_short`.
    #[inline(always)]
    pub fn set_rx_twice_short(&mut self, value: i8) -> Result<(), CanError> {
        if !(0_i8..=0_i8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: TxTwice::MESSAGE_ID,
            });
        }
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value;
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for TxTwice {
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
impl embedded_can::Frame for TxTwice {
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
/// RX_TX_1
///
/// - Standard ID: 5 (0x5)
/// - Size: 8 bytes
/// - Transmitter: Node_6789_123456789_123456789_12
#[derive(Clone, Copy)]
pub struct RxTx1 {
    raw: [u8; 8],
}
impl RxTx1 {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(StandardId::new(0x5).unwrap());
    pub const MESSAGE_SIZE: usize = 8;
    pub const SIG_USED_TWICE_EFGH_ABCDEFG_0000_MIN: i16 = 0_i16;
    pub const SIG_USED_TWICE_EFGH_ABCDEFG_0000_MAX: i16 = 0_i16;
    /// Constructs a new `RX_TX_1` message from values.
    pub fn new(sig_used_twice_efgh_abcdefg_0000: i16) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_sig_used_twice_efgh_abcdefg_0000(sig_used_twice_efgh_abcdefg_0000)?;
        Ok(res)
    }
    /// Returns the raw `RX_TX_1` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `Sig_used_twice_efgh_abcdefg_0000`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn sig_used_twice_efgh_abcdefg_0000(&self) -> i16 {
        self.sig_used_twice_efgh_abcdefg_0000_raw_val()
    }
    /// Returns the raw value of `Sig_used_twice_efgh_abcdefg_0000`.
    ///
    /// - Start bit: 0
    /// - Signal size: 9 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn sig_used_twice_efgh_abcdefg_0000_raw_val(&self) -> i16 {
        ((u16::from(self.raw[0]) | (u16::from(self.raw[1] & 0x01) << 8)).cast_signed()
            << 7) >> 7
    }
    /// Sets the raw value of `Sig_used_twice_efgh_abcdefg_0000`.
    #[inline(always)]
    pub fn set_sig_used_twice_efgh_abcdefg_0000_raw_val(&mut self, value: i16) {
        let value = u16::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (self.raw[1] & 0xfe) | ((value >> 8).to_le_bytes()[0] & 0x01);
    }
    /// Sets the value of `Sig_used_twice_efgh_abcdefg_0000`.
    #[inline(always)]
    pub fn set_sig_used_twice_efgh_abcdefg_0000(
        &mut self,
        value: i16,
    ) -> Result<(), CanError> {
        if !(0_i16..=0_i16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: RxTx1::MESSAGE_ID,
            });
        }
        let value = u16::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (self.raw[1] & 0xfe) | ((value >> 8).to_le_bytes()[0] & 0x01);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for RxTx1 {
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
impl embedded_can::Frame for RxTx1 {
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
/// MSG_CASE_TEST
///
/// - Standard ID: 4 (0x4)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct MsgCaseTest {
    raw: [u8; 8],
}
impl MsgCaseTest {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(StandardId::new(0x4).unwrap());
    pub const MESSAGE_SIZE: usize = 8;
    /// Constructs a new `MSG_CASE_TEST` message from values.
    pub fn new() -> Result<Self, CanError> {
        let res = Self { raw: [0x00; 8] };
        Ok(res)
    }
    /// Returns the raw `MSG_CASE_TEST` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
}
impl core::convert::TryFrom<&[u8]> for MsgCaseTest {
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
impl embedded_can::Frame for MsgCaseTest {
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
/// msg_case_test_2
///
/// - Standard ID: 3 (0x3)
/// - Size: 8 bytes
///
/// Renamed from `msg_case_test` to avoid a name clash.
#[derive(Clone, Copy)]
pub struct MsgCaseTest2 {
    raw: [u8; 8],
}
impl MsgCaseTest2 {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(StandardId::new(0x3).unwrap());
    pub const MESSAGE_SIZE: usize = 8;
    /// Constructs a new `msg_case_test_2` message from values.
    pub fn new() -> Result<Self, CanError> {
        let res = Self { raw: [0x00; 8] };
        Ok(res)
    }
    /// Returns the raw `msg_case_test_2` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
}
impl core::convert::TryFrom<&[u8]> for MsgCaseTest2 {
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
impl embedded_can::Frame for MsgCaseTest2 {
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
/// Msg_with_value_table_sigs
///
/// - Standard ID: 2 (0x2)
/// - Size: 3 bytes
#[derive(Clone, Copy)]
pub struct MsgWithValueTableSigs {
    raw: [u8; 3],
}
impl MsgWithValueTableSigs {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(StandardId::new(0x2).unwrap());
    pub const MESSAGE_SIZE: usize = 3;
    pub const SIG_WITH_SHORT_VAL_TABLE_MIN: i8 = 0_i8;
    pub const SIG_WITH_SHORT_VAL_TABLE_MAX: i8 = 0_i8;
    pub const SIG_WITH_LONG_VAL_TABLE_2_MIN: i8 = 0_i8;
    pub const SIG_WITH_LONG_VAL_TABLE_2_MAX: i8 = 0_i8;
    pub const SIG_WITH_LONG_VAL_TABLE_1_MIN: i8 = 0_i8;
    pub const SIG_WITH_LONG_VAL_TABLE_1_MAX: i8 = 0_i8;
    /// Constructs a new `Msg_with_value_table_sigs` message from values.
    pub fn new(
        sig_with_short_val_table: MsgWithValueTableSigsSigWithShortValTable,
        sig_with_long_val_table_2: MsgWithValueTableSigsSigWithLongValTable2,
        sig_with_long_val_table_1: MsgWithValueTableSigsSigWithLongValTable1,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 3] };
        res.set_sig_with_short_val_table(sig_with_short_val_table)?;
        res.set_sig_with_long_val_table_2(sig_with_long_val_table_2)?;
        res.set_sig_with_long_val_table_1(sig_with_long_val_table_1)?;
        Ok(res)
    }
    /// Returns the raw `Msg_with_value_table_sigs` message payload.
    pub fn raw(&self) -> &[u8; 3] {
        &self.raw
    }
    /// Returns the value of `Sig_with_short_val_table`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sig_with_short_val_table(&self) -> MsgWithValueTableSigsSigWithShortValTable {
        match self.sig_with_short_val_table_raw_val() {
            1 => {
                MsgWithValueTableSigsSigWithShortValTable::VeryLongLongLongDescriptionForTheValue0x1
            }
            0 => {
                MsgWithValueTableSigsSigWithShortValTable::VeryLongLongLongDescriptionForTheValue0x0
            }
            _ => {
                MsgWithValueTableSigsSigWithShortValTable::Other(
                    self.sig_with_short_val_table_phys_val(),
                )
            }
        }
    }
    #[inline(always)]
    fn sig_with_short_val_table_phys_val(&self) -> i8 {
        self.sig_with_short_val_table_raw_val()
    }
    /// Returns the raw value of `Sig_with_short_val_table`.
    ///
    /// - Start bit: 16
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn sig_with_short_val_table_raw_val(&self) -> i8 {
        self.raw[2].cast_signed()
    }
    /// Sets the raw value of `Sig_with_short_val_table`.
    #[inline(always)]
    pub fn set_sig_with_short_val_table_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[2] = value;
    }
    /// Sets the value of `Sig_with_short_val_table`.
    #[inline(always)]
    pub fn set_sig_with_short_val_table(
        &mut self,
        value: MsgWithValueTableSigsSigWithShortValTable,
    ) -> Result<(), CanError> {
        match value {
            MsgWithValueTableSigsSigWithShortValTable::VeryLongLongLongDescriptionForTheValue0x1 => {
                self.set_sig_with_short_val_table_raw_val(1)
            }
            MsgWithValueTableSigsSigWithShortValTable::VeryLongLongLongDescriptionForTheValue0x0 => {
                self.set_sig_with_short_val_table_raw_val(0)
            }
            MsgWithValueTableSigsSigWithShortValTable::Other(v) => {
                self.set_sig_with_short_val_table_phys_val(v)?
            }
        }
        Ok(())
    }
    #[inline(always)]
    fn set_sig_with_short_val_table_phys_val(
        &mut self,
        value: i8,
    ) -> Result<(), CanError> {
        if !(0_i8..=0_i8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MsgWithValueTableSigs::MESSAGE_ID,
            });
        }
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[2] = value;
        Ok(())
    }
    /// Returns the value of `Sig_with_long_val_table_2`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sig_with_long_val_table_2(
        &self,
    ) -> MsgWithValueTableSigsSigWithLongValTable2 {
        match self.sig_with_long_val_table_2_raw_val() {
            13 => MsgWithValueTableSigsSigWithLongValTable2::Value0xD,
            12 => MsgWithValueTableSigsSigWithLongValTable2::Dvalue0xC,
            11 => MsgWithValueTableSigsSigWithLongValTable2::Value0xB,
            10 => MsgWithValueTableSigsSigWithLongValTable2::Value0xA,
            9 => MsgWithValueTableSigsSigWithLongValTable2::Value0x9,
            8 => MsgWithValueTableSigsSigWithLongValTable2::Value0x8,
            7 => MsgWithValueTableSigsSigWithLongValTable2::Value0x7,
            6 => MsgWithValueTableSigsSigWithLongValTable2::Value0x6,
            5 => MsgWithValueTableSigsSigWithLongValTable2::Value0x5,
            4 => MsgWithValueTableSigsSigWithLongValTable2::Value0x4,
            3 => MsgWithValueTableSigsSigWithLongValTable2::Value0x3,
            2 => MsgWithValueTableSigsSigWithLongValTable2::Value0x2,
            1 => MsgWithValueTableSigsSigWithLongValTable2::Value0x1,
            0 => MsgWithValueTableSigsSigWithLongValTable2::Value0x0,
            _ => {
                MsgWithValueTableSigsSigWithLongValTable2::Other(
                    self.sig_with_long_val_table_2_phys_val(),
                )
            }
        }
    }
    #[inline(always)]
    fn sig_with_long_val_table_2_phys_val(&self) -> i8 {
        self.sig_with_long_val_table_2_raw_val()
    }
    /// Returns the raw value of `Sig_with_long_val_table_2`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn sig_with_long_val_table_2_raw_val(&self) -> i8 {
        self.raw[1].cast_signed()
    }
    /// Sets the raw value of `Sig_with_long_val_table_2`.
    #[inline(always)]
    pub fn set_sig_with_long_val_table_2_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[1] = value;
    }
    /// Sets the value of `Sig_with_long_val_table_2`.
    #[inline(always)]
    pub fn set_sig_with_long_val_table_2(
        &mut self,
        value: MsgWithValueTableSigsSigWithLongValTable2,
    ) -> Result<(), CanError> {
        match value {
            MsgWithValueTableSigsSigWithLongValTable2::Value0xD => {
                self.set_sig_with_long_val_table_2_raw_val(13)
            }
            MsgWithValueTableSigsSigWithLongValTable2::Dvalue0xC => {
                self.set_sig_with_long_val_table_2_raw_val(12)
            }
            MsgWithValueTableSigsSigWithLongValTable2::Value0xB => {
                self.set_sig_with_long_val_table_2_raw_val(11)
            }
            MsgWithValueTableSigsSigWithLongValTable2::Value0xA => {
                self.set_sig_with_long_val_table_2_raw_val(10)
            }
            MsgWithValueTableSigsSigWithLongValTable2::Value0x9 => {
                self.set_sig_with_long_val_table_2_raw_val(9)
            }
            MsgWithValueTableSigsSigWithLongValTable2::Value0x8 => {
                self.set_sig_with_long_val_table_2_raw_val(8)
            }
            MsgWithValueTableSigsSigWithLongValTable2::Value0x7 => {
                self.set_sig_with_long_val_table_2_raw_val(7)
            }
            MsgWithValueTableSigsSigWithLongValTable2::Value0x6 => {
                self.set_sig_with_long_val_table_2_raw_val(6)
            }
            MsgWithValueTableSigsSigWithLongValTable2::Value0x5 => {
                self.set_sig_with_long_val_table_2_raw_val(5)
            }
            MsgWithValueTableSigsSigWithLongValTable2::Value0x4 => {
                self.set_sig_with_long_val_table_2_raw_val(4)
            }
            MsgWithValueTableSigsSigWithLongValTable2::Value0x3 => {
                self.set_sig_with_long_val_table_2_raw_val(3)
            }
            MsgWithValueTableSigsSigWithLongValTable2::Value0x2 => {
                self.set_sig_with_long_val_table_2_raw_val(2)
            }
            MsgWithValueTableSigsSigWithLongValTable2::Value0x1 => {
                self.set_sig_with_long_val_table_2_raw_val(1)
            }
            MsgWithValueTableSigsSigWithLongValTable2::Value0x0 => {
                self.set_sig_with_long_val_table_2_raw_val(0)
            }
            MsgWithValueTableSigsSigWithLongValTable2::Other(v) => {
                self.set_sig_with_long_val_table_2_phys_val(v)?
            }
        }
        Ok(())
    }
    #[inline(always)]
    fn set_sig_with_long_val_table_2_phys_val(
        &mut self,
        value: i8,
    ) -> Result<(), CanError> {
        if !(0_i8..=0_i8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MsgWithValueTableSigs::MESSAGE_ID,
            });
        }
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[1] = value;
        Ok(())
    }
    /// Returns the value of `Sig_with_long_val_table_1`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn sig_with_long_val_table_1(
        &self,
    ) -> MsgWithValueTableSigsSigWithLongValTable1 {
        match self.sig_with_long_val_table_1_raw_val() {
            3 => MsgWithValueTableSigsSigWithLongValTable1::DescriptionForTheValue0x3,
            2 => MsgWithValueTableSigsSigWithLongValTable1::DescriptionForTheValue0x2,
            1 => MsgWithValueTableSigsSigWithLongValTable1::DescriptionForTheValue0x1,
            0 => MsgWithValueTableSigsSigWithLongValTable1::DescriptionForTheValue0x0,
            _ => {
                MsgWithValueTableSigsSigWithLongValTable1::Other(
                    self.sig_with_long_val_table_1_phys_val(),
                )
            }
        }
    }
    #[inline(always)]
    fn sig_with_long_val_table_1_phys_val(&self) -> i8 {
        self.sig_with_long_val_table_1_raw_val()
    }
    /// Returns the raw value of `Sig_with_long_val_table_1`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn sig_with_long_val_table_1_raw_val(&self) -> i8 {
        self.raw[0].cast_signed()
    }
    /// Sets the raw value of `Sig_with_long_val_table_1`.
    #[inline(always)]
    pub fn set_sig_with_long_val_table_1_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value;
    }
    /// Sets the value of `Sig_with_long_val_table_1`.
    #[inline(always)]
    pub fn set_sig_with_long_val_table_1(
        &mut self,
        value: MsgWithValueTableSigsSigWithLongValTable1,
    ) -> Result<(), CanError> {
        match value {
            MsgWithValueTableSigsSigWithLongValTable1::DescriptionForTheValue0x3 => {
                self.set_sig_with_long_val_table_1_raw_val(3)
            }
            MsgWithValueTableSigsSigWithLongValTable1::DescriptionForTheValue0x2 => {
                self.set_sig_with_long_val_table_1_raw_val(2)
            }
            MsgWithValueTableSigsSigWithLongValTable1::DescriptionForTheValue0x1 => {
                self.set_sig_with_long_val_table_1_raw_val(1)
            }
            MsgWithValueTableSigsSigWithLongValTable1::DescriptionForTheValue0x0 => {
                self.set_sig_with_long_val_table_1_raw_val(0)
            }
            MsgWithValueTableSigsSigWithLongValTable1::Other(v) => {
                self.set_sig_with_long_val_table_1_phys_val(v)?
            }
        }
        Ok(())
    }
    #[inline(always)]
    fn set_sig_with_long_val_table_1_phys_val(
        &mut self,
        value: i8,
    ) -> Result<(), CanError> {
        if !(0_i8..=0_i8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MsgWithValueTableSigs::MESSAGE_ID,
            });
        }
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value;
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for MsgWithValueTableSigs {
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
impl embedded_can::Frame for MsgWithValueTableSigs {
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
/// Defined values for Sig_with_short_val_table
#[derive(Clone, Copy, PartialEq)]
pub enum MsgWithValueTableSigsSigWithShortValTable {
    VeryLongLongLongDescriptionForTheValue0x1,
    VeryLongLongLongDescriptionForTheValue0x0,
    /// The physical value, if the raw value has no description.
    Other(i8),
}
impl From<MsgWithValueTableSigsSigWithShortValTable> for i8 {
    fn from(val: MsgWithValueTableSigsSigWithShortValTable) -> i8 {
        match val {
            MsgWithValueTableSigsSigWithShortValTable::VeryLongLongLongDescriptionForTheValue0x1 => {
                1
            }
            MsgWithValueTableSigsSigWithShortValTable::VeryLongLongLongDescriptionForTheValue0x0 => {
                0
            }
            MsgWithValueTableSigsSigWithShortValTable::Other(x) => x,
        }
    }
}
/// Defined values for Sig_with_long_val_table_2
#[derive(Clone, Copy, PartialEq)]
pub enum MsgWithValueTableSigsSigWithLongValTable2 {
    Value0xD,
    Dvalue0xC,
    Value0xB,
    Value0xA,
    Value0x9,
    Value0x8,
    Value0x7,
    Value0x6,
    Value0x5,
    Value0x4,
    Value0x3,
    Value0x2,
    Value0x1,
    Value0x0,
    /// The physical value, if the raw value has no description.
    Other(i8),
}
impl From<MsgWithValueTableSigsSigWithLongValTable2> for i8 {
    fn from(val: MsgWithValueTableSigsSigWithLongValTable2) -> i8 {
        match val {
            MsgWithValueTableSigsSigWithLongValTable2::Value0xD => 13,
            MsgWithValueTableSigsSigWithLongValTable2::Dvalue0xC => 12,
            MsgWithValueTableSigsSigWithLongValTable2::Value0xB => 11,
            MsgWithValueTableSigsSigWithLongValTable2::Value0xA => 10,
            MsgWithValueTableSigsSigWithLongValTable2::Value0x9 => 9,
            MsgWithValueTableSigsSigWithLongValTable2::Value0x8 => 8,
            MsgWithValueTableSigsSigWithLongValTable2::Value0x7 => 7,
            MsgWithValueTableSigsSigWithLongValTable2::Value0x6 => 6,
            MsgWithValueTableSigsSigWithLongValTable2::Value0x5 => 5,
            MsgWithValueTableSigsSigWithLongValTable2::Value0x4 => 4,
            MsgWithValueTableSigsSigWithLongValTable2::Value0x3 => 3,
            MsgWithValueTableSigsSigWithLongValTable2::Value0x2 => 2,
            MsgWithValueTableSigsSigWithLongValTable2::Value0x1 => 1,
            MsgWithValueTableSigsSigWithLongValTable2::Value0x0 => 0,
            MsgWithValueTableSigsSigWithLongValTable2::Other(x) => x,
        }
    }
}
/// Defined values for Sig_with_long_val_table_1
#[derive(Clone, Copy, PartialEq)]
pub enum MsgWithValueTableSigsSigWithLongValTable1 {
    DescriptionForTheValue0x3,
    DescriptionForTheValue0x2,
    DescriptionForTheValue0x1,
    DescriptionForTheValue0x0,
    /// The physical value, if the raw value has no description.
    Other(i8),
}
impl From<MsgWithValueTableSigsSigWithLongValTable1> for i8 {
    fn from(val: MsgWithValueTableSigsSigWithLongValTable1) -> i8 {
        match val {
            MsgWithValueTableSigsSigWithLongValTable1::DescriptionForTheValue0x3 => 3,
            MsgWithValueTableSigsSigWithLongValTable1::DescriptionForTheValue0x2 => 2,
            MsgWithValueTableSigsSigWithLongValTable1::DescriptionForTheValue0x1 => 1,
            MsgWithValueTableSigsSigWithLongValTable1::DescriptionForTheValue0x0 => 0,
            MsgWithValueTableSigsSigWithLongValTable1::Other(x) => x,
        }
    }
}
/// Msg_Long_Name_56789_1234567_0000
///
/// - Standard ID: 1 (0x1)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct MsgLongName5678912345670000 {
    raw: [u8; 8],
}
impl MsgLongName5678912345670000 {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(StandardId::new(0x1).unwrap());
    pub const MESSAGE_SIZE: usize = 8;
    pub const RX_TWICE_11111111111111111111111_MIN: i8 = 0_i8;
    pub const RX_TWICE_11111111111111111111111_MAX: i8 = 0_i8;
    pub const SIG_USED_TWICE_EFGH_ABCDEFG_0001_MIN: i8 = 0_i8;
    pub const SIG_USED_TWICE_EFGH_ABCDEFG_0001_MAX: i8 = 0_i8;
    /// Constructs a new `Msg_Long_Name_56789_1234567_0000` message from values.
    pub fn new(
        rx_twice_11111111111111111111111: i8,
        sig_used_twice_efgh_abcdefg_0001: i8,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_rx_twice_11111111111111111111111(rx_twice_11111111111111111111111)?;
        res.set_sig_used_twice_efgh_abcdefg_0001(sig_used_twice_efgh_abcdefg_0001)?;
        Ok(res)
    }
    /// Returns the raw `Msg_Long_Name_56789_1234567_0000` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `rx_twice_11111111111111111111111`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn rx_twice_11111111111111111111111(&self) -> i8 {
        self.rx_twice_11111111111111111111111_raw_val()
    }
    /// Returns the raw value of `rx_twice_11111111111111111111111`.
    ///
    /// - Start bit: 8
    /// - Signal size: 2 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn rx_twice_11111111111111111111111_raw_val(&self) -> i8 {
        ((self.raw[1] & 0x03).cast_signed() << 6) >> 6
    }
    /// Sets the raw value of `rx_twice_11111111111111111111111`.
    #[inline(always)]
    pub fn set_rx_twice_11111111111111111111111_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[1] = (self.raw[1] & 0xfc) | (value & 0x03);
    }
    /// Sets the value of `rx_twice_11111111111111111111111`.
    #[inline(always)]
    pub fn set_rx_twice_11111111111111111111111(
        &mut self,
        value: i8,
    ) -> Result<(), CanError> {
        if !(0_i8..=0_i8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MsgLongName5678912345670000::MESSAGE_ID,
            });
        }
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[1] = (self.raw[1] & 0xfc) | (value & 0x03);
        Ok(())
    }
    /// Returns the value of `Sig_used_twice_efgh_abcdefg_0001`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn sig_used_twice_efgh_abcdefg_0001(&self) -> i8 {
        self.sig_used_twice_efgh_abcdefg_0001_raw_val()
    }
    /// Returns the raw value of `Sig_used_twice_efgh_abcdefg_0001`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn sig_used_twice_efgh_abcdefg_0001_raw_val(&self) -> i8 {
        self.raw[0].cast_signed()
    }
    /// Sets the raw value of `Sig_used_twice_efgh_abcdefg_0001`.
    #[inline(always)]
    pub fn set_sig_used_twice_efgh_abcdefg_0001_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value;
    }
    /// Sets the value of `Sig_used_twice_efgh_abcdefg_0001`.
    #[inline(always)]
    pub fn set_sig_used_twice_efgh_abcdefg_0001(
        &mut self,
        value: i8,
    ) -> Result<(), CanError> {
        if !(0_i8..=0_i8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MsgLongName5678912345670000::MESSAGE_ID,
            });
        }
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value;
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for MsgLongName5678912345670000 {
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
impl embedded_can::Frame for MsgLongName5678912345670000 {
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
/// Msg_Long_Name_56789_1234567_0001
///
/// - Standard ID: 0 (0x0)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct MsgLongName5678912345670001 {
    raw: [u8; 8],
}
impl MsgLongName5678912345670001 {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(StandardId::new(0x0).unwrap());
    pub const MESSAGE_SIZE: usize = 8;
    pub const RX_TWICE_SHORT_MIN: i8 = 0_i8;
    pub const RX_TWICE_SHORT_MAX: i8 = 0_i8;
    pub const SIG_USED_TWICE_EFGH_ABCDEFG_0002_MIN: i8 = 0_i8;
    pub const SIG_USED_TWICE_EFGH_ABCDEFG_0002_MAX: i8 = 0_i8;
    /// Constructs a new `Msg_Long_Name_56789_1234567_0001` message from values.
    pub fn new(
        rx_twice_short: i8,
        sig_used_twice_efgh_abcdefg_0002: i8,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_rx_twice_short(rx_twice_short)?;
        res.set_sig_used_twice_efgh_abcdefg_0002(sig_used_twice_efgh_abcdefg_0002)?;
        Ok(res)
    }
    /// Returns the raw `Msg_Long_Name_56789_1234567_0001` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `rx_twice_short`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn rx_twice_short(&self) -> i8 {
        self.rx_twice_short_raw_val()
    }
    /// Returns the raw value of `rx_twice_short`.
    ///
    /// - Start bit: 8
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn rx_twice_short_raw_val(&self) -> i8 {
        self.raw[1].cast_signed()
    }
    /// Sets the raw value of `rx_twice_short`.
    #[inline(always)]
    pub fn set_rx_twice_short_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[1] = value;
    }
    /// Sets the value of `rx_twice_short`.
    #[inline(always)]
    pub fn set_rx_twice_short(&mut self, value: i8) -> Result<(), CanError> {
        if !(0_i8..=0_i8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MsgLongName5678912345670001::MESSAGE_ID,
            });
        }
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[1] = value;
        Ok(())
    }
    /// Returns the value of `Sig_used_twice_efgh_abcdefg_0002`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn sig_used_twice_efgh_abcdefg_0002(&self) -> i8 {
        self.sig_used_twice_efgh_abcdefg_0002_raw_val()
    }
    /// Returns the raw value of `Sig_used_twice_efgh_abcdefg_0002`.
    ///
    /// - Start bit: 0
    /// - Signal size: 6 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn sig_used_twice_efgh_abcdefg_0002_raw_val(&self) -> i8 {
        ((self.raw[0] & 0x3f).cast_signed() << 2) >> 2
    }
    /// Sets the raw value of `Sig_used_twice_efgh_abcdefg_0002`.
    #[inline(always)]
    pub fn set_sig_used_twice_efgh_abcdefg_0002_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = (self.raw[0] & 0xc0) | (value & 0x3f);
    }
    /// Sets the value of `Sig_used_twice_efgh_abcdefg_0002`.
    #[inline(always)]
    pub fn set_sig_used_twice_efgh_abcdefg_0002(
        &mut self,
        value: i8,
    ) -> Result<(), CanError> {
        if !(0_i8..=0_i8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: MsgLongName5678912345670001::MESSAGE_ID,
            });
        }
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = (self.raw[0] & 0xc0) | (value & 0x3f);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for MsgLongName5678912345670001 {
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
impl embedded_can::Frame for MsgLongName5678912345670001 {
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
