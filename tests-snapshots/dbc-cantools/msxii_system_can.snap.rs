/// The name of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_NAME: &str = "msxii_system_can";
/// The version of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_VERSION: &str = "";
#[allow(unused_imports)]
use embedded_can::{Id, StandardId, ExtendedId};
/// All messages
#[derive(Clone)]
pub enum Messages {
    /// BATTERY_VT
    BatteryVt(BatteryVt),
}
impl Messages {
    /// Read message from CAN frame
    #[inline(never)]
    pub fn from_can_message(id: Id, payload: &[u8]) -> Result<Self, CanError> {
        let res = match id {
            BatteryVt::MESSAGE_ID => Messages::BatteryVt(BatteryVt::try_from(payload)?),
            id => return Err(CanError::UnknownMessageId(id)),
        };
        Ok(res)
    }
}
/// BATTERY_VT
///
/// - Standard ID: 1025 (0x401)
/// - Size: 6 bytes
/// - Transmitter: BMS
#[derive(Clone, Copy)]
pub struct BatteryVt {
    raw: [u8; 6],
}
impl BatteryVt {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x401).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 6;
    pub const MODULE_TEMP_35_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_35_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_34_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_34_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_33_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_33_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_32_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_32_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_31_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_31_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_30_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_30_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_29_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_29_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_28_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_28_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_27_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_27_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_26_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_26_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_25_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_25_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_24_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_24_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_23_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_23_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_22_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_22_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_21_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_21_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_20_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_20_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_19_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_19_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_18_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_18_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_17_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_17_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_16_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_16_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_15_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_15_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_14_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_14_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_13_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_13_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_12_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_12_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_11_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_11_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_10_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_10_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_09_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_09_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_08_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_08_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_07_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_07_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_06_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_06_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_05_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_05_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_04_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_04_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_03_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_03_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_02_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_02_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_01_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_01_MAX: u16 = 0_u16;
    pub const MODULE_TEMP_00_MIN: u16 = 0_u16;
    pub const MODULE_TEMP_00_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_35_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_35_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_34_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_34_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_33_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_33_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_32_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_32_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_31_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_31_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_30_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_30_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_29_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_29_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_28_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_28_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_27_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_27_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_26_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_26_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_25_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_25_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_24_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_24_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_23_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_23_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_22_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_22_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_21_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_21_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_20_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_20_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_19_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_19_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_18_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_18_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_17_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_17_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_16_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_16_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_15_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_15_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_14_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_14_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_13_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_13_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_12_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_12_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_11_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_11_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_10_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_10_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_09_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_09_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_08_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_08_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_07_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_07_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_06_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_06_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_05_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_05_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_04_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_04_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_03_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_03_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_02_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_02_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_01_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_01_MAX: u16 = 0_u16;
    pub const MODULE_VOLTAGE_00_MIN: u16 = 0_u16;
    pub const MODULE_VOLTAGE_00_MAX: u16 = 0_u16;
    pub const BATTERY_VT_INDEX_MIN: u16 = 0_u16;
    pub const BATTERY_VT_INDEX_MAX: u16 = 0_u16;
    /// Constructs a new `BATTERY_VT` message from values.
    pub fn new(battery_vt_index: u16) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 6] };
        res.set_battery_vt_index(battery_vt_index)?;
        Ok(res)
    }
    /// Returns the raw `BATTERY_VT` message payload.
    pub fn raw(&self) -> &[u8; 6] {
        &self.raw
    }
    /// Returns the raw value of `BATTERY_VT_INDEX`.
    ///
    /// - Start bit: 0
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn battery_vt_index_raw_val(&self) -> u16 {
        u16::from(self.raw[0]) | (u16::from(self.raw[1]) << 8)
    }
    /// Sets the raw value of `BATTERY_VT_INDEX`.
    #[allow(dead_code)]
    #[inline(always)]
    fn set_battery_vt_index_raw_val(&mut self, value: u16) {
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
    }
    /// Selects the active multiplexed sub-message for `BATTERY_VT_INDEX`.
    pub fn battery_vt_index_multiplexed(
        &mut self,
    ) -> Result<BatteryVtBatteryVtIndexIndex, CanError> {
        match self.battery_vt_index_raw_val() {
            0 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M0(BatteryVtBatteryVtIndexM0 {
                        raw: self.raw,
                    }),
                )
            }
            1 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M1(BatteryVtBatteryVtIndexM1 {
                        raw: self.raw,
                    }),
                )
            }
            2 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M2(BatteryVtBatteryVtIndexM2 {
                        raw: self.raw,
                    }),
                )
            }
            3 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M3(BatteryVtBatteryVtIndexM3 {
                        raw: self.raw,
                    }),
                )
            }
            4 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M4(BatteryVtBatteryVtIndexM4 {
                        raw: self.raw,
                    }),
                )
            }
            5 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M5(BatteryVtBatteryVtIndexM5 {
                        raw: self.raw,
                    }),
                )
            }
            6 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M6(BatteryVtBatteryVtIndexM6 {
                        raw: self.raw,
                    }),
                )
            }
            7 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M7(BatteryVtBatteryVtIndexM7 {
                        raw: self.raw,
                    }),
                )
            }
            8 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M8(BatteryVtBatteryVtIndexM8 {
                        raw: self.raw,
                    }),
                )
            }
            9 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M9(BatteryVtBatteryVtIndexM9 {
                        raw: self.raw,
                    }),
                )
            }
            10 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M10(BatteryVtBatteryVtIndexM10 {
                        raw: self.raw,
                    }),
                )
            }
            11 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M11(BatteryVtBatteryVtIndexM11 {
                        raw: self.raw,
                    }),
                )
            }
            12 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M12(BatteryVtBatteryVtIndexM12 {
                        raw: self.raw,
                    }),
                )
            }
            13 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M13(BatteryVtBatteryVtIndexM13 {
                        raw: self.raw,
                    }),
                )
            }
            14 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M14(BatteryVtBatteryVtIndexM14 {
                        raw: self.raw,
                    }),
                )
            }
            15 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M15(BatteryVtBatteryVtIndexM15 {
                        raw: self.raw,
                    }),
                )
            }
            16 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M16(BatteryVtBatteryVtIndexM16 {
                        raw: self.raw,
                    }),
                )
            }
            17 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M17(BatteryVtBatteryVtIndexM17 {
                        raw: self.raw,
                    }),
                )
            }
            18 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M18(BatteryVtBatteryVtIndexM18 {
                        raw: self.raw,
                    }),
                )
            }
            19 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M19(BatteryVtBatteryVtIndexM19 {
                        raw: self.raw,
                    }),
                )
            }
            20 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M20(BatteryVtBatteryVtIndexM20 {
                        raw: self.raw,
                    }),
                )
            }
            21 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M21(BatteryVtBatteryVtIndexM21 {
                        raw: self.raw,
                    }),
                )
            }
            22 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M22(BatteryVtBatteryVtIndexM22 {
                        raw: self.raw,
                    }),
                )
            }
            23 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M23(BatteryVtBatteryVtIndexM23 {
                        raw: self.raw,
                    }),
                )
            }
            24 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M24(BatteryVtBatteryVtIndexM24 {
                        raw: self.raw,
                    }),
                )
            }
            25 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M25(BatteryVtBatteryVtIndexM25 {
                        raw: self.raw,
                    }),
                )
            }
            26 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M26(BatteryVtBatteryVtIndexM26 {
                        raw: self.raw,
                    }),
                )
            }
            27 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M27(BatteryVtBatteryVtIndexM27 {
                        raw: self.raw,
                    }),
                )
            }
            28 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M28(BatteryVtBatteryVtIndexM28 {
                        raw: self.raw,
                    }),
                )
            }
            29 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M29(BatteryVtBatteryVtIndexM29 {
                        raw: self.raw,
                    }),
                )
            }
            30 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M30(BatteryVtBatteryVtIndexM30 {
                        raw: self.raw,
                    }),
                )
            }
            31 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M31(BatteryVtBatteryVtIndexM31 {
                        raw: self.raw,
                    }),
                )
            }
            32 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M32(BatteryVtBatteryVtIndexM32 {
                        raw: self.raw,
                    }),
                )
            }
            33 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M33(BatteryVtBatteryVtIndexM33 {
                        raw: self.raw,
                    }),
                )
            }
            34 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M34(BatteryVtBatteryVtIndexM34 {
                        raw: self.raw,
                    }),
                )
            }
            35 => {
                Ok(
                    BatteryVtBatteryVtIndexIndex::M35(BatteryVtBatteryVtIndexM35 {
                        raw: self.raw,
                    }),
                )
            }
            index => {
                Err(CanError::InvalidMultiplexor {
                    message_id: BatteryVt::MESSAGE_ID,
                    multiplexor: index,
                })
            }
        }
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    fn set_battery_vt_index(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[0] = value.to_le_bytes()[0];
        self.raw[1] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m0(&mut self, value: BatteryVtBatteryVtIndexM0) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(0);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m1(&mut self, value: BatteryVtBatteryVtIndexM1) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(1);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m2(&mut self, value: BatteryVtBatteryVtIndexM2) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(2);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m3(&mut self, value: BatteryVtBatteryVtIndexM3) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(3);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m4(&mut self, value: BatteryVtBatteryVtIndexM4) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(4);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m5(&mut self, value: BatteryVtBatteryVtIndexM5) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(5);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m6(&mut self, value: BatteryVtBatteryVtIndexM6) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(6);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m7(&mut self, value: BatteryVtBatteryVtIndexM7) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(7);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m8(&mut self, value: BatteryVtBatteryVtIndexM8) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(8);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m9(&mut self, value: BatteryVtBatteryVtIndexM9) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(9);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m10(
        &mut self,
        value: BatteryVtBatteryVtIndexM10,
    ) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(10);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m11(
        &mut self,
        value: BatteryVtBatteryVtIndexM11,
    ) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(11);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m12(
        &mut self,
        value: BatteryVtBatteryVtIndexM12,
    ) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(12);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m13(
        &mut self,
        value: BatteryVtBatteryVtIndexM13,
    ) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(13);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m14(
        &mut self,
        value: BatteryVtBatteryVtIndexM14,
    ) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(14);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m15(
        &mut self,
        value: BatteryVtBatteryVtIndexM15,
    ) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(15);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m16(
        &mut self,
        value: BatteryVtBatteryVtIndexM16,
    ) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(16);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m17(
        &mut self,
        value: BatteryVtBatteryVtIndexM17,
    ) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(17);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m18(
        &mut self,
        value: BatteryVtBatteryVtIndexM18,
    ) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(18);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m19(
        &mut self,
        value: BatteryVtBatteryVtIndexM19,
    ) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(19);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m20(
        &mut self,
        value: BatteryVtBatteryVtIndexM20,
    ) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(20);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m21(
        &mut self,
        value: BatteryVtBatteryVtIndexM21,
    ) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(21);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m22(
        &mut self,
        value: BatteryVtBatteryVtIndexM22,
    ) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(22);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m23(
        &mut self,
        value: BatteryVtBatteryVtIndexM23,
    ) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(23);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m24(
        &mut self,
        value: BatteryVtBatteryVtIndexM24,
    ) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(24);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m25(
        &mut self,
        value: BatteryVtBatteryVtIndexM25,
    ) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(25);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m26(
        &mut self,
        value: BatteryVtBatteryVtIndexM26,
    ) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(26);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m27(
        &mut self,
        value: BatteryVtBatteryVtIndexM27,
    ) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(27);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m28(
        &mut self,
        value: BatteryVtBatteryVtIndexM28,
    ) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(28);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m29(
        &mut self,
        value: BatteryVtBatteryVtIndexM29,
    ) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(29);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m30(
        &mut self,
        value: BatteryVtBatteryVtIndexM30,
    ) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(30);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m31(
        &mut self,
        value: BatteryVtBatteryVtIndexM31,
    ) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(31);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m32(
        &mut self,
        value: BatteryVtBatteryVtIndexM32,
    ) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(32);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m33(
        &mut self,
        value: BatteryVtBatteryVtIndexM33,
    ) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(33);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m34(
        &mut self,
        value: BatteryVtBatteryVtIndexM34,
    ) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(34);
        Ok(())
    }
    /// Sets the value of `BATTERY_VT_INDEX`.
    #[inline(always)]
    pub fn set_m35(
        &mut self,
        value: BatteryVtBatteryVtIndexM35,
    ) -> Result<(), CanError> {
        self.raw[2] = value.raw[2];
        self.raw[3] = value.raw[3];
        self.raw[4] = value.raw[4];
        self.raw[5] = value.raw[5];
        self.set_battery_vt_index_raw_val(35);
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for BatteryVt {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 6 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 6];
        raw.copy_from_slice(&payload[..6]);
        Ok(Self { raw })
    }
}
impl embedded_can::Frame for BatteryVt {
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
/// Defined values for multiplexed signal BATTERY_VT
pub enum BatteryVtBatteryVtIndexIndex {
    M0(BatteryVtBatteryVtIndexM0),
    M1(BatteryVtBatteryVtIndexM1),
    M2(BatteryVtBatteryVtIndexM2),
    M3(BatteryVtBatteryVtIndexM3),
    M4(BatteryVtBatteryVtIndexM4),
    M5(BatteryVtBatteryVtIndexM5),
    M6(BatteryVtBatteryVtIndexM6),
    M7(BatteryVtBatteryVtIndexM7),
    M8(BatteryVtBatteryVtIndexM8),
    M9(BatteryVtBatteryVtIndexM9),
    M10(BatteryVtBatteryVtIndexM10),
    M11(BatteryVtBatteryVtIndexM11),
    M12(BatteryVtBatteryVtIndexM12),
    M13(BatteryVtBatteryVtIndexM13),
    M14(BatteryVtBatteryVtIndexM14),
    M15(BatteryVtBatteryVtIndexM15),
    M16(BatteryVtBatteryVtIndexM16),
    M17(BatteryVtBatteryVtIndexM17),
    M18(BatteryVtBatteryVtIndexM18),
    M19(BatteryVtBatteryVtIndexM19),
    M20(BatteryVtBatteryVtIndexM20),
    M21(BatteryVtBatteryVtIndexM21),
    M22(BatteryVtBatteryVtIndexM22),
    M23(BatteryVtBatteryVtIndexM23),
    M24(BatteryVtBatteryVtIndexM24),
    M25(BatteryVtBatteryVtIndexM25),
    M26(BatteryVtBatteryVtIndexM26),
    M27(BatteryVtBatteryVtIndexM27),
    M28(BatteryVtBatteryVtIndexM28),
    M29(BatteryVtBatteryVtIndexM29),
    M30(BatteryVtBatteryVtIndexM30),
    M31(BatteryVtBatteryVtIndexM31),
    M32(BatteryVtBatteryVtIndexM32),
    M33(BatteryVtBatteryVtIndexM33),
    M34(BatteryVtBatteryVtIndexM34),
    M35(BatteryVtBatteryVtIndexM35),
}
pub struct BatteryVtBatteryVtIndexM0 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM0 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM0 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_00`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_00(&self) -> u16 {
        self.module_temp_00_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_00`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_00_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_00`.
    #[inline(always)]
    pub fn set_module_temp_00_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_00`.
    #[inline(always)]
    pub fn set_module_temp_00(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_00`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_00(&self) -> u16 {
        self.module_voltage_00_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_00`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_00_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_00`.
    #[inline(always)]
    pub fn set_module_voltage_00_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_00`.
    #[inline(always)]
    pub fn set_module_voltage_00(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM1 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM1 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM1 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_01`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_01(&self) -> u16 {
        self.module_temp_01_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_01`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_01_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_01`.
    #[inline(always)]
    pub fn set_module_temp_01_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_01`.
    #[inline(always)]
    pub fn set_module_temp_01(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_01`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_01(&self) -> u16 {
        self.module_voltage_01_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_01`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_01_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_01`.
    #[inline(always)]
    pub fn set_module_voltage_01_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_01`.
    #[inline(always)]
    pub fn set_module_voltage_01(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM2 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM2 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM2 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_02`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_02(&self) -> u16 {
        self.module_temp_02_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_02`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_02_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_02`.
    #[inline(always)]
    pub fn set_module_temp_02_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_02`.
    #[inline(always)]
    pub fn set_module_temp_02(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_02`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_02(&self) -> u16 {
        self.module_voltage_02_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_02`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_02_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_02`.
    #[inline(always)]
    pub fn set_module_voltage_02_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_02`.
    #[inline(always)]
    pub fn set_module_voltage_02(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM3 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM3 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM3 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_03`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_03(&self) -> u16 {
        self.module_temp_03_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_03`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_03_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_03`.
    #[inline(always)]
    pub fn set_module_temp_03_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_03`.
    #[inline(always)]
    pub fn set_module_temp_03(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_03`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_03(&self) -> u16 {
        self.module_voltage_03_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_03`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_03_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_03`.
    #[inline(always)]
    pub fn set_module_voltage_03_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_03`.
    #[inline(always)]
    pub fn set_module_voltage_03(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM4 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM4 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM4 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_04`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_04(&self) -> u16 {
        self.module_temp_04_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_04`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_04_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_04`.
    #[inline(always)]
    pub fn set_module_temp_04_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_04`.
    #[inline(always)]
    pub fn set_module_temp_04(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_04`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_04(&self) -> u16 {
        self.module_voltage_04_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_04`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_04_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_04`.
    #[inline(always)]
    pub fn set_module_voltage_04_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_04`.
    #[inline(always)]
    pub fn set_module_voltage_04(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM5 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM5 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM5 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_05`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_05(&self) -> u16 {
        self.module_temp_05_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_05`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_05_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_05`.
    #[inline(always)]
    pub fn set_module_temp_05_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_05`.
    #[inline(always)]
    pub fn set_module_temp_05(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_05`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_05(&self) -> u16 {
        self.module_voltage_05_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_05`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_05_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_05`.
    #[inline(always)]
    pub fn set_module_voltage_05_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_05`.
    #[inline(always)]
    pub fn set_module_voltage_05(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM6 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM6 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM6 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_06`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_06(&self) -> u16 {
        self.module_temp_06_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_06`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_06_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_06`.
    #[inline(always)]
    pub fn set_module_temp_06_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_06`.
    #[inline(always)]
    pub fn set_module_temp_06(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_06`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_06(&self) -> u16 {
        self.module_voltage_06_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_06`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_06_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_06`.
    #[inline(always)]
    pub fn set_module_voltage_06_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_06`.
    #[inline(always)]
    pub fn set_module_voltage_06(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM7 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM7 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM7 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_07`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_07(&self) -> u16 {
        self.module_temp_07_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_07`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_07_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_07`.
    #[inline(always)]
    pub fn set_module_temp_07_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_07`.
    #[inline(always)]
    pub fn set_module_temp_07(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_07`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_07(&self) -> u16 {
        self.module_voltage_07_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_07`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_07_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_07`.
    #[inline(always)]
    pub fn set_module_voltage_07_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_07`.
    #[inline(always)]
    pub fn set_module_voltage_07(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM8 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM8 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM8 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_08`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_08(&self) -> u16 {
        self.module_temp_08_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_08`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_08_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_08`.
    #[inline(always)]
    pub fn set_module_temp_08_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_08`.
    #[inline(always)]
    pub fn set_module_temp_08(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_08`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_08(&self) -> u16 {
        self.module_voltage_08_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_08`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_08_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_08`.
    #[inline(always)]
    pub fn set_module_voltage_08_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_08`.
    #[inline(always)]
    pub fn set_module_voltage_08(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM9 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM9 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM9 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_09`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_09(&self) -> u16 {
        self.module_temp_09_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_09`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_09_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_09`.
    #[inline(always)]
    pub fn set_module_temp_09_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_09`.
    #[inline(always)]
    pub fn set_module_temp_09(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_09`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_09(&self) -> u16 {
        self.module_voltage_09_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_09`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_09_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_09`.
    #[inline(always)]
    pub fn set_module_voltage_09_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_09`.
    #[inline(always)]
    pub fn set_module_voltage_09(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM10 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM10 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM10 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_10`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_10(&self) -> u16 {
        self.module_temp_10_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_10`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_10_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_10`.
    #[inline(always)]
    pub fn set_module_temp_10_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_10`.
    #[inline(always)]
    pub fn set_module_temp_10(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_10`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_10(&self) -> u16 {
        self.module_voltage_10_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_10`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_10_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_10`.
    #[inline(always)]
    pub fn set_module_voltage_10_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_10`.
    #[inline(always)]
    pub fn set_module_voltage_10(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM11 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM11 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM11 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_11`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_11(&self) -> u16 {
        self.module_temp_11_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_11`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_11_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_11`.
    #[inline(always)]
    pub fn set_module_temp_11_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_11`.
    #[inline(always)]
    pub fn set_module_temp_11(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_11`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_11(&self) -> u16 {
        self.module_voltage_11_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_11`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_11_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_11`.
    #[inline(always)]
    pub fn set_module_voltage_11_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_11`.
    #[inline(always)]
    pub fn set_module_voltage_11(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM12 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM12 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM12 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_12`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_12(&self) -> u16 {
        self.module_temp_12_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_12`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_12_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_12`.
    #[inline(always)]
    pub fn set_module_temp_12_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_12`.
    #[inline(always)]
    pub fn set_module_temp_12(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_12`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_12(&self) -> u16 {
        self.module_voltage_12_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_12`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_12_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_12`.
    #[inline(always)]
    pub fn set_module_voltage_12_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_12`.
    #[inline(always)]
    pub fn set_module_voltage_12(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM13 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM13 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM13 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_13`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_13(&self) -> u16 {
        self.module_temp_13_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_13`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_13_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_13`.
    #[inline(always)]
    pub fn set_module_temp_13_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_13`.
    #[inline(always)]
    pub fn set_module_temp_13(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_13`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_13(&self) -> u16 {
        self.module_voltage_13_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_13`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_13_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_13`.
    #[inline(always)]
    pub fn set_module_voltage_13_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_13`.
    #[inline(always)]
    pub fn set_module_voltage_13(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM14 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM14 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM14 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_14`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_14(&self) -> u16 {
        self.module_temp_14_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_14`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_14_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_14`.
    #[inline(always)]
    pub fn set_module_temp_14_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_14`.
    #[inline(always)]
    pub fn set_module_temp_14(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_14`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_14(&self) -> u16 {
        self.module_voltage_14_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_14`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_14_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_14`.
    #[inline(always)]
    pub fn set_module_voltage_14_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_14`.
    #[inline(always)]
    pub fn set_module_voltage_14(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM15 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM15 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM15 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_15`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_15(&self) -> u16 {
        self.module_temp_15_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_15`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_15_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_15`.
    #[inline(always)]
    pub fn set_module_temp_15_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_15`.
    #[inline(always)]
    pub fn set_module_temp_15(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_15`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_15(&self) -> u16 {
        self.module_voltage_15_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_15`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_15_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_15`.
    #[inline(always)]
    pub fn set_module_voltage_15_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_15`.
    #[inline(always)]
    pub fn set_module_voltage_15(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM16 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM16 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM16 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_16`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_16(&self) -> u16 {
        self.module_temp_16_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_16`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_16_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_16`.
    #[inline(always)]
    pub fn set_module_temp_16_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_16`.
    #[inline(always)]
    pub fn set_module_temp_16(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_16`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_16(&self) -> u16 {
        self.module_voltage_16_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_16`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_16_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_16`.
    #[inline(always)]
    pub fn set_module_voltage_16_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_16`.
    #[inline(always)]
    pub fn set_module_voltage_16(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM17 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM17 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM17 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_17`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_17(&self) -> u16 {
        self.module_temp_17_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_17`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_17_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_17`.
    #[inline(always)]
    pub fn set_module_temp_17_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_17`.
    #[inline(always)]
    pub fn set_module_temp_17(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_17`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_17(&self) -> u16 {
        self.module_voltage_17_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_17`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_17_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_17`.
    #[inline(always)]
    pub fn set_module_voltage_17_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_17`.
    #[inline(always)]
    pub fn set_module_voltage_17(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM18 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM18 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM18 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_18`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_18(&self) -> u16 {
        self.module_temp_18_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_18`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_18_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_18`.
    #[inline(always)]
    pub fn set_module_temp_18_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_18`.
    #[inline(always)]
    pub fn set_module_temp_18(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_18`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_18(&self) -> u16 {
        self.module_voltage_18_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_18`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_18_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_18`.
    #[inline(always)]
    pub fn set_module_voltage_18_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_18`.
    #[inline(always)]
    pub fn set_module_voltage_18(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM19 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM19 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM19 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_19`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_19(&self) -> u16 {
        self.module_temp_19_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_19`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_19_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_19`.
    #[inline(always)]
    pub fn set_module_temp_19_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_19`.
    #[inline(always)]
    pub fn set_module_temp_19(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_19`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_19(&self) -> u16 {
        self.module_voltage_19_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_19`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_19_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_19`.
    #[inline(always)]
    pub fn set_module_voltage_19_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_19`.
    #[inline(always)]
    pub fn set_module_voltage_19(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM20 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM20 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM20 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_20`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_20(&self) -> u16 {
        self.module_temp_20_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_20`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_20_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_20`.
    #[inline(always)]
    pub fn set_module_temp_20_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_20`.
    #[inline(always)]
    pub fn set_module_temp_20(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_20`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_20(&self) -> u16 {
        self.module_voltage_20_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_20`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_20_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_20`.
    #[inline(always)]
    pub fn set_module_voltage_20_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_20`.
    #[inline(always)]
    pub fn set_module_voltage_20(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM21 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM21 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM21 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_21`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_21(&self) -> u16 {
        self.module_temp_21_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_21`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_21_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_21`.
    #[inline(always)]
    pub fn set_module_temp_21_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_21`.
    #[inline(always)]
    pub fn set_module_temp_21(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_21`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_21(&self) -> u16 {
        self.module_voltage_21_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_21`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_21_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_21`.
    #[inline(always)]
    pub fn set_module_voltage_21_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_21`.
    #[inline(always)]
    pub fn set_module_voltage_21(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM22 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM22 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM22 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_22`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_22(&self) -> u16 {
        self.module_temp_22_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_22`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_22_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_22`.
    #[inline(always)]
    pub fn set_module_temp_22_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_22`.
    #[inline(always)]
    pub fn set_module_temp_22(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_22`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_22(&self) -> u16 {
        self.module_voltage_22_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_22`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_22_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_22`.
    #[inline(always)]
    pub fn set_module_voltage_22_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_22`.
    #[inline(always)]
    pub fn set_module_voltage_22(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM23 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM23 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM23 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_23`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_23(&self) -> u16 {
        self.module_temp_23_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_23`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_23_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_23`.
    #[inline(always)]
    pub fn set_module_temp_23_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_23`.
    #[inline(always)]
    pub fn set_module_temp_23(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_23`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_23(&self) -> u16 {
        self.module_voltage_23_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_23`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_23_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_23`.
    #[inline(always)]
    pub fn set_module_voltage_23_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_23`.
    #[inline(always)]
    pub fn set_module_voltage_23(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM24 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM24 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM24 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_24`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_24(&self) -> u16 {
        self.module_temp_24_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_24`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_24_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_24`.
    #[inline(always)]
    pub fn set_module_temp_24_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_24`.
    #[inline(always)]
    pub fn set_module_temp_24(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_24`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_24(&self) -> u16 {
        self.module_voltage_24_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_24`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_24_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_24`.
    #[inline(always)]
    pub fn set_module_voltage_24_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_24`.
    #[inline(always)]
    pub fn set_module_voltage_24(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM25 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM25 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM25 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_25`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_25(&self) -> u16 {
        self.module_temp_25_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_25`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_25_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_25`.
    #[inline(always)]
    pub fn set_module_temp_25_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_25`.
    #[inline(always)]
    pub fn set_module_temp_25(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_25`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_25(&self) -> u16 {
        self.module_voltage_25_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_25`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_25_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_25`.
    #[inline(always)]
    pub fn set_module_voltage_25_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_25`.
    #[inline(always)]
    pub fn set_module_voltage_25(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM26 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM26 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM26 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_26`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_26(&self) -> u16 {
        self.module_temp_26_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_26`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_26_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_26`.
    #[inline(always)]
    pub fn set_module_temp_26_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_26`.
    #[inline(always)]
    pub fn set_module_temp_26(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_26`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_26(&self) -> u16 {
        self.module_voltage_26_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_26`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_26_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_26`.
    #[inline(always)]
    pub fn set_module_voltage_26_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_26`.
    #[inline(always)]
    pub fn set_module_voltage_26(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM27 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM27 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM27 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_27`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_27(&self) -> u16 {
        self.module_temp_27_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_27`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_27_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_27`.
    #[inline(always)]
    pub fn set_module_temp_27_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_27`.
    #[inline(always)]
    pub fn set_module_temp_27(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_27`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_27(&self) -> u16 {
        self.module_voltage_27_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_27`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_27_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_27`.
    #[inline(always)]
    pub fn set_module_voltage_27_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_27`.
    #[inline(always)]
    pub fn set_module_voltage_27(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM28 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM28 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM28 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_28`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_28(&self) -> u16 {
        self.module_temp_28_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_28`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_28_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_28`.
    #[inline(always)]
    pub fn set_module_temp_28_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_28`.
    #[inline(always)]
    pub fn set_module_temp_28(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_28`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_28(&self) -> u16 {
        self.module_voltage_28_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_28`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_28_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_28`.
    #[inline(always)]
    pub fn set_module_voltage_28_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_28`.
    #[inline(always)]
    pub fn set_module_voltage_28(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM29 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM29 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM29 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_29`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_29(&self) -> u16 {
        self.module_temp_29_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_29`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_29_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_29`.
    #[inline(always)]
    pub fn set_module_temp_29_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_29`.
    #[inline(always)]
    pub fn set_module_temp_29(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_29`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_29(&self) -> u16 {
        self.module_voltage_29_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_29`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_29_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_29`.
    #[inline(always)]
    pub fn set_module_voltage_29_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_29`.
    #[inline(always)]
    pub fn set_module_voltage_29(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM30 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM30 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM30 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_30`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_30(&self) -> u16 {
        self.module_temp_30_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_30`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_30_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_30`.
    #[inline(always)]
    pub fn set_module_temp_30_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_30`.
    #[inline(always)]
    pub fn set_module_temp_30(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_30`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_30(&self) -> u16 {
        self.module_voltage_30_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_30`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_30_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_30`.
    #[inline(always)]
    pub fn set_module_voltage_30_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_30`.
    #[inline(always)]
    pub fn set_module_voltage_30(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM31 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM31 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM31 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_31`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_31(&self) -> u16 {
        self.module_temp_31_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_31`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_31_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_31`.
    #[inline(always)]
    pub fn set_module_temp_31_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_31`.
    #[inline(always)]
    pub fn set_module_temp_31(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_31`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_31(&self) -> u16 {
        self.module_voltage_31_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_31`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_31_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_31`.
    #[inline(always)]
    pub fn set_module_voltage_31_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_31`.
    #[inline(always)]
    pub fn set_module_voltage_31(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM32 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM32 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM32 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_32`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_32(&self) -> u16 {
        self.module_temp_32_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_32`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_32_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_32`.
    #[inline(always)]
    pub fn set_module_temp_32_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_32`.
    #[inline(always)]
    pub fn set_module_temp_32(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_32`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_32(&self) -> u16 {
        self.module_voltage_32_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_32`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_32_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_32`.
    #[inline(always)]
    pub fn set_module_voltage_32_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_32`.
    #[inline(always)]
    pub fn set_module_voltage_32(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM33 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM33 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM33 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_33`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_33(&self) -> u16 {
        self.module_temp_33_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_33`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_33_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_33`.
    #[inline(always)]
    pub fn set_module_temp_33_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_33`.
    #[inline(always)]
    pub fn set_module_temp_33(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_33`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_33(&self) -> u16 {
        self.module_voltage_33_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_33`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_33_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_33`.
    #[inline(always)]
    pub fn set_module_voltage_33_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_33`.
    #[inline(always)]
    pub fn set_module_voltage_33(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM34 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM34 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM34 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_34`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_34(&self) -> u16 {
        self.module_temp_34_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_34`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_34_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_34`.
    #[inline(always)]
    pub fn set_module_temp_34_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_34`.
    #[inline(always)]
    pub fn set_module_temp_34(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_34`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_34(&self) -> u16 {
        self.module_voltage_34_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_34`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_34_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_34`.
    #[inline(always)]
    pub fn set_module_voltage_34_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_34`.
    #[inline(always)]
    pub fn set_module_voltage_34(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
}
pub struct BatteryVtBatteryVtIndexM35 {
    raw: [u8; 6],
}
impl Default for BatteryVtBatteryVtIndexM35 {
    fn default() -> Self {
        Self::new()
    }
}
impl BatteryVtBatteryVtIndexM35 {
    pub fn new() -> Self {
        Self { raw: [0x00; 6] }
    }
    /// Returns the value of `MODULE_TEMP_35`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_temp_35(&self) -> u16 {
        self.module_temp_35_raw_val()
    }
    /// Returns the raw value of `MODULE_TEMP_35`.
    ///
    /// - Start bit: 32
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_temp_35_raw_val(&self) -> u16 {
        u16::from(self.raw[4]) | (u16::from(self.raw[5]) << 8)
    }
    /// Sets the raw value of `MODULE_TEMP_35`.
    #[inline(always)]
    pub fn set_module_temp_35_raw_val(&mut self, value: u16) {
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_TEMP_35`.
    #[inline(always)]
    pub fn set_module_temp_35(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[4] = value.to_le_bytes()[0];
        self.raw[5] = (value >> 8).to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `MODULE_VOLTAGE_35`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn module_voltage_35(&self) -> u16 {
        self.module_voltage_35_raw_val()
    }
    /// Returns the raw value of `MODULE_VOLTAGE_35`.
    ///
    /// - Start bit: 16
    /// - Signal size: 16 bits
    /// - Byte order: LittleEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn module_voltage_35_raw_val(&self) -> u16 {
        u16::from(self.raw[2]) | (u16::from(self.raw[3]) << 8)
    }
    /// Sets the raw value of `MODULE_VOLTAGE_35`.
    #[inline(always)]
    pub fn set_module_voltage_35_raw_val(&mut self, value: u16) {
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
    }
    /// Sets the value of `MODULE_VOLTAGE_35`.
    #[inline(always)]
    pub fn set_module_voltage_35(&mut self, value: u16) -> Result<(), CanError> {
        if !(0_u16..=0_u16).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: BatteryVt::MESSAGE_ID,
            });
        }
        self.raw[2] = value.to_le_bytes()[0];
        self.raw[3] = (value >> 8).to_le_bytes()[0];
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
