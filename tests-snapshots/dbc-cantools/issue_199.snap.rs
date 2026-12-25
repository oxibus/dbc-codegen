/// The name of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_NAME: &str = "issue_199";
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
    /// DriverDoorStatus
    DriverDoorStatus(DriverDoorStatus),
    /// Chime
    Chime(Chime),
    /// BlinkerStatus
    BlinkerStatus(BlinkerStatus),
    /// SteeringWheelAngle
    SteeringWheelAngle(SteeringWheelAngle),
    /// GearShifter
    GearShifter(GearShifter),
    /// GasPedalRegenCruise
    GasPedalRegenCruise(GasPedalRegenCruise),
    /// BrakePedal
    BrakePedal(BrakePedal),
    /// WheelSpeed
    WheelSpeed(WheelSpeed),
    /// VehicleSpeed
    VehicleSpeed(VehicleSpeed),
    /// CruiseButtons
    CruiseButtons(CruiseButtons),
    /// CruiseButtons2
    CruiseButtons2(CruiseButtons2),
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
            DriverDoorStatus::MESSAGE_ID => {
                Messages::DriverDoorStatus(DriverDoorStatus::try_from(payload)?)
            }
            Chime::MESSAGE_ID => Messages::Chime(Chime::try_from(payload)?),
            BlinkerStatus::MESSAGE_ID => {
                Messages::BlinkerStatus(BlinkerStatus::try_from(payload)?)
            }
            SteeringWheelAngle::MESSAGE_ID => {
                Messages::SteeringWheelAngle(SteeringWheelAngle::try_from(payload)?)
            }
            GearShifter::MESSAGE_ID => {
                Messages::GearShifter(GearShifter::try_from(payload)?)
            }
            GasPedalRegenCruise::MESSAGE_ID => {
                Messages::GasPedalRegenCruise(GasPedalRegenCruise::try_from(payload)?)
            }
            BrakePedal::MESSAGE_ID => {
                Messages::BrakePedal(BrakePedal::try_from(payload)?)
            }
            WheelSpeed::MESSAGE_ID => {
                Messages::WheelSpeed(WheelSpeed::try_from(payload)?)
            }
            VehicleSpeed::MESSAGE_ID => {
                Messages::VehicleSpeed(VehicleSpeed::try_from(payload)?)
            }
            CruiseButtons::MESSAGE_ID => {
                Messages::CruiseButtons(CruiseButtons::try_from(payload)?)
            }
            CruiseButtons2::MESSAGE_ID => {
                Messages::CruiseButtons2(CruiseButtons2::try_from(payload)?)
            }
            id => return Err(CanError::UnknownMessageId(id)),
        };
        Ok(res)
    }
}
/// DriverDoorStatus
///
/// - Standard ID: 0 (0x0)
/// - Size: 1 bytes
/// - Transmitter: GMLAN
#[allow(clippy::pedantic)]
#[derive(Clone, Copy)]
pub struct DriverDoorStatus {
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
impl DriverDoorStatus {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(StandardId::new(0x0).unwrap());
    pub const MESSAGE_SIZE: usize = 1;
    /// Constructs a new `DriverDoorStatus` message from values.
    pub fn new(
        driver_door_opened: DriverDoorStatusDriverDoorOpened,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 1] };
        res.set_driver_door_opened(driver_door_opened)?;
        Ok(res)
    }
    /// Returns the raw `DriverDoorStatus` message payload.
    pub fn raw(&self) -> &[u8; 1] {
        &self.raw
    }
    /// Returns the value of `DriverDoorOpened`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: NEO
    #[inline(always)]
    pub fn driver_door_opened(&self) -> DriverDoorStatusDriverDoorOpened {
        let signal = self.raw[0] & 0x01;
        match signal {
            1 => DriverDoorStatusDriverDoorOpened::Opened,
            0 => DriverDoorStatusDriverDoorOpened::Closed,
            _ => {
                DriverDoorStatusDriverDoorOpened::_Other(
                    self.driver_door_opened_phys_val(),
                )
            }
        }
    }
    #[inline(always)]
    fn driver_door_opened_phys_val(&self) -> bool {
        self.driver_door_opened_raw_val() == 1
    }
    /// Returns the raw value of `DriverDoorOpened`.
    ///
    /// - Start bit: 0
    /// - Signal size: 1 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn driver_door_opened_raw_val(&self) -> u8 {
        self.raw[0] & 0x01
    }
    /// Sets the raw value of `DriverDoorOpened`.
    #[inline(always)]
    pub fn set_driver_door_opened_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0xfe) | (value & 0x01);
    }
    /// Sets the value of `DriverDoorOpened`.
    #[inline(always)]
    pub fn set_driver_door_opened(
        &mut self,
        value: DriverDoorStatusDriverDoorOpened,
    ) -> Result<(), CanError> {
        let value = bool::from(value);
        let value = value as u8;
        self.raw[0] = (self.raw[0] & 0xfe) | (value & 0x01);
        Ok(())
    }
}
#[allow(clippy::pedantic)]
impl core::convert::TryFrom<&[u8]> for DriverDoorStatus {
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
impl embedded_can::Frame for DriverDoorStatus {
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
/// Defined values for DriverDoorOpened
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
pub enum DriverDoorStatusDriverDoorOpened {
    Opened,
    Closed,
    _Other(bool),
}
#[allow(clippy::pedantic)]
impl From<DriverDoorStatusDriverDoorOpened> for bool {
    fn from(val: DriverDoorStatusDriverDoorOpened) -> bool {
        match val {
            DriverDoorStatusDriverDoorOpened::Opened => true,
            DriverDoorStatusDriverDoorOpened::Closed => false,
            DriverDoorStatusDriverDoorOpened::_Other(x) => x,
        }
    }
}
/// Chime
///
/// - Standard ID: 0 (0x0)
/// - Size: 5 bytes
/// - Transmitter: NEO
#[allow(clippy::pedantic)]
#[derive(Clone, Copy)]
pub struct Chime {
    raw: [u8; 5],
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
impl Chime {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(StandardId::new(0x0).unwrap());
    pub const MESSAGE_SIZE: usize = 5;
    pub const CHIME_TYPE_MIN: u8 = 0_u8;
    pub const CHIME_TYPE_MAX: u8 = 0_u8;
    pub const CHIME_REPEAT_MIN: u8 = 0_u8;
    pub const CHIME_REPEAT_MAX: u8 = 0_u8;
    pub const CHIME_DURATION_MIN: u8 = 0_u8;
    pub const CHIME_DURATION_MAX: u8 = 0_u8;
    pub const CHIME_BYTE5_MIN: u8 = 0_u8;
    pub const CHIME_BYTE5_MAX: u8 = 0_u8;
    pub const CHIME_BYTE4_MIN: u8 = 0_u8;
    pub const CHIME_BYTE4_MAX: u8 = 0_u8;
    /// Constructs a new `Chime` message from values.
    pub fn new(
        chime_type: u8,
        chime_repeat: u8,
        chime_duration: u8,
        chime_byte5: u8,
        chime_byte4: u8,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 5] };
        res.set_chime_type(chime_type)?;
        res.set_chime_repeat(chime_repeat)?;
        res.set_chime_duration(chime_duration)?;
        res.set_chime_byte5(chime_byte5)?;
        res.set_chime_byte4(chime_byte4)?;
        Ok(res)
    }
    /// Returns the raw `Chime` message payload.
    pub fn raw(&self) -> &[u8; 5] {
        &self.raw
    }
    /// Returns the value of `ChimeType`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: GMLAN
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn chime_type(&self) -> u8 {
        self.chime_type_raw_val()
    }
    /// Returns the raw value of `ChimeType`.
    ///
    /// - Start bit: 7
    /// - Signal size: 8 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn chime_type_raw_val(&self) -> u8 {
        self.raw[0]
    }
    /// Sets the raw value of `ChimeType`.
    #[inline(always)]
    pub fn set_chime_type_raw_val(&mut self, value: u8) {
        self.raw[0] = value;
    }
    /// Sets the value of `ChimeType`.
    #[inline(always)]
    pub fn set_chime_type(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: Chime::MESSAGE_ID,
            });
        }
        self.raw[0] = value;
        Ok(())
    }
    /// Returns the value of `ChimeRepeat`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: GMLAN
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn chime_repeat(&self) -> u8 {
        self.chime_repeat_raw_val()
    }
    /// Returns the raw value of `ChimeRepeat`.
    ///
    /// - Start bit: 23
    /// - Signal size: 8 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn chime_repeat_raw_val(&self) -> u8 {
        self.raw[2]
    }
    /// Sets the raw value of `ChimeRepeat`.
    #[inline(always)]
    pub fn set_chime_repeat_raw_val(&mut self, value: u8) {
        self.raw[2] = value;
    }
    /// Sets the value of `ChimeRepeat`.
    #[inline(always)]
    pub fn set_chime_repeat(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: Chime::MESSAGE_ID,
            });
        }
        self.raw[2] = value;
        Ok(())
    }
    /// Returns the value of `ChimeDuration`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: GMLAN
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn chime_duration(&self) -> u8 {
        self.chime_duration_raw_val()
    }
    /// Returns the raw value of `ChimeDuration`.
    ///
    /// - Start bit: 15
    /// - Signal size: 8 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn chime_duration_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `ChimeDuration`.
    #[inline(always)]
    pub fn set_chime_duration_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Sets the value of `ChimeDuration`.
    #[inline(always)]
    pub fn set_chime_duration(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: Chime::MESSAGE_ID,
            });
        }
        self.raw[1] = value;
        Ok(())
    }
    /// Returns the value of `ChimeByte5`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: GMLAN
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn chime_byte5(&self) -> u8 {
        self.chime_byte5_raw_val()
    }
    /// Returns the raw value of `ChimeByte5`.
    ///
    /// - Start bit: 39
    /// - Signal size: 8 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn chime_byte5_raw_val(&self) -> u8 {
        self.raw[4]
    }
    /// Sets the raw value of `ChimeByte5`.
    #[inline(always)]
    pub fn set_chime_byte5_raw_val(&mut self, value: u8) {
        self.raw[4] = value;
    }
    /// Sets the value of `ChimeByte5`.
    #[inline(always)]
    pub fn set_chime_byte5(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: Chime::MESSAGE_ID,
            });
        }
        self.raw[4] = value;
        Ok(())
    }
    /// Returns the value of `ChimeByte4`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: GMLAN
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn chime_byte4(&self) -> u8 {
        self.chime_byte4_raw_val()
    }
    /// Returns the raw value of `ChimeByte4`.
    ///
    /// - Start bit: 31
    /// - Signal size: 8 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn chime_byte4_raw_val(&self) -> u8 {
        self.raw[3]
    }
    /// Sets the raw value of `ChimeByte4`.
    #[inline(always)]
    pub fn set_chime_byte4_raw_val(&mut self, value: u8) {
        self.raw[3] = value;
    }
    /// Sets the value of `ChimeByte4`.
    #[inline(always)]
    pub fn set_chime_byte4(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 0_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: Chime::MESSAGE_ID,
            });
        }
        self.raw[3] = value;
        Ok(())
    }
}
#[allow(clippy::pedantic)]
impl core::convert::TryFrom<&[u8]> for Chime {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 5 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 5];
        raw.copy_from_slice(&payload[..5]);
        Ok(Self { raw })
    }
}
#[allow(clippy::pedantic)]
impl embedded_can::Frame for Chime {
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
/// Defined values for DriverDoorOpened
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
pub enum ChimeDriverDoorOpened {
    Opened,
    Closed,
    _Other(bool),
}
#[allow(clippy::pedantic)]
impl From<ChimeDriverDoorOpened> for bool {
    fn from(val: ChimeDriverDoorOpened) -> bool {
        match val {
            ChimeDriverDoorOpened::Opened => true,
            ChimeDriverDoorOpened::Closed => false,
            ChimeDriverDoorOpened::_Other(x) => x,
        }
    }
}
/// BlinkerStatus
///
/// - Standard ID: 49152 (0xc000)
/// - Size: 5 bytes
/// - Transmitter: GMLAN
#[allow(clippy::pedantic)]
#[derive(Clone, Copy)]
pub struct BlinkerStatus {
    raw: [u8; 5],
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
impl BlinkerStatus {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0xc000).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 5;
    /// Constructs a new `BlinkerStatus` message from values.
    pub fn new(
        right_blinker: BlinkerStatusRightBlinker,
        left_blinker: BlinkerStatusLeftBlinker,
        blinker_light: BlinkerStatusBlinkerLight,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 5] };
        res.set_right_blinker(right_blinker)?;
        res.set_left_blinker(left_blinker)?;
        res.set_blinker_light(blinker_light)?;
        Ok(res)
    }
    /// Returns the raw `BlinkerStatus` message payload.
    pub fn raw(&self) -> &[u8; 5] {
        &self.raw
    }
    /// Returns the value of `RightBlinker`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: NEO
    #[inline(always)]
    pub fn right_blinker(&self) -> BlinkerStatusRightBlinker {
        let signal = (self.raw[0] >> 6) & 0x01;
        match signal {
            1 => BlinkerStatusRightBlinker::Active,
            0 => BlinkerStatusRightBlinker::Inactive,
            _ => BlinkerStatusRightBlinker::_Other(self.right_blinker_phys_val()),
        }
    }
    #[inline(always)]
    fn right_blinker_phys_val(&self) -> bool {
        self.right_blinker_raw_val() == 1
    }
    /// Returns the raw value of `RightBlinker`.
    ///
    /// - Start bit: 6
    /// - Signal size: 1 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn right_blinker_raw_val(&self) -> u8 {
        (self.raw[0] >> 6) & 0x01
    }
    /// Sets the raw value of `RightBlinker`.
    #[inline(always)]
    pub fn set_right_blinker_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0xbf) | ((value << 6) & 0x40);
    }
    /// Sets the value of `RightBlinker`.
    #[inline(always)]
    pub fn set_right_blinker(
        &mut self,
        value: BlinkerStatusRightBlinker,
    ) -> Result<(), CanError> {
        let value = bool::from(value);
        let value = value as u8;
        self.raw[0] = (self.raw[0] & 0xbf) | ((value << 6) & 0x40);
        Ok(())
    }
    /// Returns the value of `LeftBlinker`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: NEO
    #[inline(always)]
    pub fn left_blinker(&self) -> BlinkerStatusLeftBlinker {
        let signal = self.raw[0] >> 7;
        match signal {
            1 => BlinkerStatusLeftBlinker::Active,
            0 => BlinkerStatusLeftBlinker::Inactive,
            _ => BlinkerStatusLeftBlinker::_Other(self.left_blinker_phys_val()),
        }
    }
    #[inline(always)]
    fn left_blinker_phys_val(&self) -> bool {
        self.left_blinker_raw_val() == 1
    }
    /// Returns the raw value of `LeftBlinker`.
    ///
    /// - Start bit: 7
    /// - Signal size: 1 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn left_blinker_raw_val(&self) -> u8 {
        self.raw[0] >> 7
    }
    /// Sets the raw value of `LeftBlinker`.
    #[inline(always)]
    pub fn set_left_blinker_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0x7f) | ((value << 7) & 0x80);
    }
    /// Sets the value of `LeftBlinker`.
    #[inline(always)]
    pub fn set_left_blinker(
        &mut self,
        value: BlinkerStatusLeftBlinker,
    ) -> Result<(), CanError> {
        let value = bool::from(value);
        let value = value as u8;
        self.raw[0] = (self.raw[0] & 0x7f) | ((value << 7) & 0x80);
        Ok(())
    }
    /// Returns the value of `BlinkerLight`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: NEO
    #[inline(always)]
    pub fn blinker_light(&self) -> BlinkerStatusBlinkerLight {
        let signal = (self.raw[3] >> 1) & 0x01;
        match signal {
            1 => BlinkerStatusBlinkerLight::Active,
            0 => BlinkerStatusBlinkerLight::Inactive,
            _ => BlinkerStatusBlinkerLight::_Other(self.blinker_light_phys_val()),
        }
    }
    #[inline(always)]
    fn blinker_light_phys_val(&self) -> bool {
        self.blinker_light_raw_val() == 1
    }
    /// Returns the raw value of `BlinkerLight`.
    ///
    /// - Start bit: 25
    /// - Signal size: 1 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn blinker_light_raw_val(&self) -> u8 {
        (self.raw[3] >> 1) & 0x01
    }
    /// Sets the raw value of `BlinkerLight`.
    #[inline(always)]
    pub fn set_blinker_light_raw_val(&mut self, value: u8) {
        self.raw[3] = (self.raw[3] & 0xfd) | ((value << 1) & 0x02);
    }
    /// Sets the value of `BlinkerLight`.
    #[inline(always)]
    pub fn set_blinker_light(
        &mut self,
        value: BlinkerStatusBlinkerLight,
    ) -> Result<(), CanError> {
        let value = bool::from(value);
        let value = value as u8;
        self.raw[3] = (self.raw[3] & 0xfd) | ((value << 1) & 0x02);
        Ok(())
    }
}
#[allow(clippy::pedantic)]
impl core::convert::TryFrom<&[u8]> for BlinkerStatus {
    type Error = CanError;
    #[inline(always)]
    fn try_from(payload: &[u8]) -> Result<Self, Self::Error> {
        if payload.len() != 5 {
            return Err(CanError::InvalidPayloadSize);
        }
        let mut raw = [0u8; 5];
        raw.copy_from_slice(&payload[..5]);
        Ok(Self { raw })
    }
}
#[allow(clippy::pedantic)]
impl embedded_can::Frame for BlinkerStatus {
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
/// Defined values for RightBlinker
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
pub enum BlinkerStatusRightBlinker {
    Active,
    Inactive,
    _Other(bool),
}
#[allow(clippy::pedantic)]
impl From<BlinkerStatusRightBlinker> for bool {
    fn from(val: BlinkerStatusRightBlinker) -> bool {
        match val {
            BlinkerStatusRightBlinker::Active => true,
            BlinkerStatusRightBlinker::Inactive => false,
            BlinkerStatusRightBlinker::_Other(x) => x,
        }
    }
}
/// Defined values for LeftBlinker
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
pub enum BlinkerStatusLeftBlinker {
    Active,
    Inactive,
    _Other(bool),
}
#[allow(clippy::pedantic)]
impl From<BlinkerStatusLeftBlinker> for bool {
    fn from(val: BlinkerStatusLeftBlinker) -> bool {
        match val {
            BlinkerStatusLeftBlinker::Active => true,
            BlinkerStatusLeftBlinker::Inactive => false,
            BlinkerStatusLeftBlinker::_Other(x) => x,
        }
    }
}
/// Defined values for BlinkerLight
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
pub enum BlinkerStatusBlinkerLight {
    Active,
    Inactive,
    _Other(bool),
}
#[allow(clippy::pedantic)]
impl From<BlinkerStatusBlinkerLight> for bool {
    fn from(val: BlinkerStatusBlinkerLight) -> bool {
        match val {
            BlinkerStatusBlinkerLight::Active => true,
            BlinkerStatusBlinkerLight::Inactive => false,
            BlinkerStatusBlinkerLight::_Other(x) => x,
        }
    }
}
/// SteeringWheelAngle
///
/// - Standard ID: 0 (0x0)
/// - Size: 8 bytes
/// - Transmitter: GMLAN
#[allow(clippy::pedantic)]
#[derive(Clone, Copy)]
pub struct SteeringWheelAngle {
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
impl SteeringWheelAngle {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(StandardId::new(0x0).unwrap());
    pub const MESSAGE_SIZE: usize = 8;
    pub const STEERING_WHEEL_ANGLE_MIN: f32 = -540_f32;
    pub const STEERING_WHEEL_ANGLE_MAX: f32 = 540_f32;
    /// Constructs a new `SteeringWheelAngle` message from values.
    pub fn new(steering_wheel_angle: f32) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_steering_wheel_angle(steering_wheel_angle)?;
        Ok(res)
    }
    /// Returns the raw `SteeringWheelAngle` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `SteeringWheelAngle`.
    ///
    /// - Min: -540
    /// - Max: 540
    /// - Unit: "deg"
    /// - Receivers: NEO
    /// - Factor: 0.0625
    /// - Offset: 0
    #[inline(always)]
    pub fn steering_wheel_angle(&self) -> f32 {
        let signal = ((u16::from(self.raw[4]) << 8) | u16::from(self.raw[5]))
            .cast_signed();
        let factor = 0.0625_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `SteeringWheelAngle`.
    ///
    /// - Start bit: 39
    /// - Signal size: 16 bits
    /// - Byte order: BigEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn steering_wheel_angle_raw_val(&self) -> i16 {
        ((u16::from(self.raw[4]) << 8) | u16::from(self.raw[5])).cast_signed()
    }
    /// Sets the raw value of `SteeringWheelAngle`.
    #[inline(always)]
    pub fn set_steering_wheel_angle_raw_val(&mut self, value: i16) {
        let value = u16::from_ne_bytes(value.to_ne_bytes());
        self.raw[4] = (value >> 8).to_le_bytes()[0];
        self.raw[5] = value.to_le_bytes()[0];
    }
    /// Sets the value of `SteeringWheelAngle`.
    #[inline(always)]
    pub fn set_steering_wheel_angle(&mut self, value: f32) -> Result<(), CanError> {
        if value < -540_f32 || 540_f32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: SteeringWheelAngle::MESSAGE_ID,
            });
        }
        let factor = 0.0625_f32;
        let offset = 0_f32;
        let value = (value - offset) / factor;
        if !(value > -32769_f32 && value < 32768_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: SteeringWheelAngle::MESSAGE_ID,
            });
        }
        let value = value as i16;
        let value = u16::from_ne_bytes(value.to_ne_bytes());
        self.raw[4] = (value >> 8).to_le_bytes()[0];
        self.raw[5] = value.to_le_bytes()[0];
        Ok(())
    }
}
#[allow(clippy::pedantic)]
impl core::convert::TryFrom<&[u8]> for SteeringWheelAngle {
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
impl embedded_can::Frame for SteeringWheelAngle {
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
/// Defined values for DriverDoorOpened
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
pub enum SteeringWheelAngleDriverDoorOpened {
    Opened,
    Closed,
    _Other(bool),
}
#[allow(clippy::pedantic)]
impl From<SteeringWheelAngleDriverDoorOpened> for bool {
    fn from(val: SteeringWheelAngleDriverDoorOpened) -> bool {
        match val {
            SteeringWheelAngleDriverDoorOpened::Opened => true,
            SteeringWheelAngleDriverDoorOpened::Closed => false,
            SteeringWheelAngleDriverDoorOpened::_Other(x) => x,
        }
    }
}
/// GearShifter
///
/// - Standard ID: 49152 (0xc000)
/// - Size: 8 bytes
/// - Transmitter: GMLAN
#[allow(clippy::pedantic)]
#[derive(Clone, Copy)]
pub struct GearShifter {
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
impl GearShifter {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0xc000).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const GEAR_SHIFTER_MIN: u8 = 0_u8;
    pub const GEAR_SHIFTER_MAX: u8 = 3_u8;
    /// Constructs a new `GearShifter` message from values.
    pub fn new(gear_shifter: GearShifterGearShifter) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_gear_shifter(gear_shifter)?;
        Ok(res)
    }
    /// Returns the raw `GearShifter` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `GearShifter`.
    ///
    /// - Min: 0
    /// - Max: 3
    /// - Unit: Not specified
    /// - Receivers: NEO
    #[inline(always)]
    pub fn gear_shifter(&self) -> GearShifterGearShifter {
        let signal = self.raw[2] & 0x03;
        match signal {
            3 => GearShifterGearShifter::Park,
            0 => GearShifterGearShifter::DriveLow,
            _ => GearShifterGearShifter::_Other(self.gear_shifter_phys_val()),
        }
    }
    #[inline(always)]
    fn gear_shifter_phys_val(&self) -> u8 {
        self.gear_shifter_raw_val()
    }
    /// Returns the raw value of `GearShifter`.
    ///
    /// - Start bit: 17
    /// - Signal size: 2 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn gear_shifter_raw_val(&self) -> u8 {
        self.raw[2] & 0x03
    }
    /// Sets the raw value of `GearShifter`.
    #[inline(always)]
    pub fn set_gear_shifter_raw_val(&mut self, value: u8) {
        self.raw[2] = (self.raw[2] & 0xfc) | (value & 0x03);
    }
    /// Sets the value of `GearShifter`.
    #[inline(always)]
    pub fn set_gear_shifter(
        &mut self,
        value: GearShifterGearShifter,
    ) -> Result<(), CanError> {
        let value = u8::from(value);
        if value < 0_u8 || 3_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: GearShifter::MESSAGE_ID,
            });
        }
        self.raw[2] = (self.raw[2] & 0xfc) | (value & 0x03);
        Ok(())
    }
}
#[allow(clippy::pedantic)]
impl core::convert::TryFrom<&[u8]> for GearShifter {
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
impl embedded_can::Frame for GearShifter {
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
/// Defined values for RightBlinker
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
pub enum GearShifterRightBlinker {
    Active,
    Inactive,
    _Other(bool),
}
#[allow(clippy::pedantic)]
impl From<GearShifterRightBlinker> for bool {
    fn from(val: GearShifterRightBlinker) -> bool {
        match val {
            GearShifterRightBlinker::Active => true,
            GearShifterRightBlinker::Inactive => false,
            GearShifterRightBlinker::_Other(x) => x,
        }
    }
}
/// Defined values for LeftBlinker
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
pub enum GearShifterLeftBlinker {
    Active,
    Inactive,
    _Other(bool),
}
#[allow(clippy::pedantic)]
impl From<GearShifterLeftBlinker> for bool {
    fn from(val: GearShifterLeftBlinker) -> bool {
        match val {
            GearShifterLeftBlinker::Active => true,
            GearShifterLeftBlinker::Inactive => false,
            GearShifterLeftBlinker::_Other(x) => x,
        }
    }
}
/// Defined values for BlinkerLight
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
pub enum GearShifterBlinkerLight {
    Active,
    Inactive,
    _Other(bool),
}
#[allow(clippy::pedantic)]
impl From<GearShifterBlinkerLight> for bool {
    fn from(val: GearShifterBlinkerLight) -> bool {
        match val {
            GearShifterBlinkerLight::Active => true,
            GearShifterBlinkerLight::Inactive => false,
            GearShifterBlinkerLight::_Other(x) => x,
        }
    }
}
/// GasPedalRegenCruise
///
/// - Standard ID: 40960 (0xa000)
/// - Size: 8 bytes
/// - Transmitter: GMLAN
#[allow(clippy::pedantic)]
#[derive(Clone, Copy)]
pub struct GasPedalRegenCruise {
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
impl GasPedalRegenCruise {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0xa000).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const GAS_PEDAL_MIN: u8 = 0_u8;
    pub const GAS_PEDAL_MAX: u8 = 254_u8;
    pub const GEAR_SHIFTER2_NOT_USED_MIN: u8 = 0_u8;
    pub const GEAR_SHIFTER2_NOT_USED_MAX: u8 = 255_u8;
    /// Constructs a new `GasPedalRegenCruise` message from values.
    pub fn new(
        cruise_control_active: GasPedalRegenCruiseCruiseControlActive,
        max_regen: bool,
        gas_pedal: u8,
        gear_shifter2_not_used: u8,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_cruise_control_active(cruise_control_active)?;
        res.set_max_regen(max_regen)?;
        res.set_gas_pedal(gas_pedal)?;
        res.set_gear_shifter2_not_used(gear_shifter2_not_used)?;
        Ok(res)
    }
    /// Returns the raw `GasPedalRegenCruise` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `CruiseControlActive`.
    ///
    /// - Min: 0
    /// - Max: 0
    /// - Unit: Not specified
    /// - Receivers: GMLAN
    #[inline(always)]
    pub fn cruise_control_active(&self) -> GasPedalRegenCruiseCruiseControlActive {
        let signal = self.raw[7] & 0x01;
        match signal {
            1 => GasPedalRegenCruiseCruiseControlActive::Active,
            0 => GasPedalRegenCruiseCruiseControlActive::Inactive,
            _ => {
                GasPedalRegenCruiseCruiseControlActive::_Other(
                    self.cruise_control_active_phys_val(),
                )
            }
        }
    }
    #[inline(always)]
    fn cruise_control_active_phys_val(&self) -> bool {
        self.cruise_control_active_raw_val() == 1
    }
    /// Returns the raw value of `CruiseControlActive`.
    ///
    /// - Start bit: 56
    /// - Signal size: 1 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn cruise_control_active_raw_val(&self) -> u8 {
        self.raw[7] & 0x01
    }
    /// Sets the raw value of `CruiseControlActive`.
    #[inline(always)]
    pub fn set_cruise_control_active_raw_val(&mut self, value: u8) {
        self.raw[7] = (self.raw[7] & 0xfe) | (value & 0x01);
    }
    /// Sets the value of `CruiseControlActive`.
    #[inline(always)]
    pub fn set_cruise_control_active(
        &mut self,
        value: GasPedalRegenCruiseCruiseControlActive,
    ) -> Result<(), CanError> {
        let value = bool::from(value);
        let value = value as u8;
        self.raw[7] = (self.raw[7] & 0xfe) | (value & 0x01);
        Ok(())
    }
    /// Returns the value of `MaxRegen`.
    ///
    /// - Min: 0
    /// - Max: 1
    /// - Unit: Not specified
    /// - Receivers: GMLAN, NEO
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn max_regen(&self) -> bool {
        self.max_regen_raw_val() == 1
    }
    /// Returns the raw value of `MaxRegen`.
    ///
    /// - Start bit: 12
    /// - Signal size: 1 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn max_regen_raw_val(&self) -> u8 {
        (self.raw[1] >> 4) & 0x01
    }
    /// Sets the raw value of `MaxRegen`.
    #[inline(always)]
    pub fn set_max_regen_raw_val(&mut self, value: u8) {
        self.raw[1] = (self.raw[1] & 0xef) | ((value << 4) & 0x10);
    }
    /// Sets the value of `MaxRegen`.
    #[inline(always)]
    pub fn set_max_regen(&mut self, value: bool) -> Result<(), CanError> {
        let value = value as u8;
        self.raw[1] = (self.raw[1] & 0xef) | ((value << 4) & 0x10);
        Ok(())
    }
    /// Returns the value of `GasPedal`.
    ///
    /// - Min: 0
    /// - Max: 254
    /// - Unit: Not specified
    /// - Receivers: GMLAN, NEO
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn gas_pedal(&self) -> u8 {
        self.gas_pedal_raw_val()
    }
    /// Returns the raw value of `GasPedal`.
    ///
    /// - Start bit: 47
    /// - Signal size: 8 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn gas_pedal_raw_val(&self) -> u8 {
        self.raw[5]
    }
    /// Sets the raw value of `GasPedal`.
    #[inline(always)]
    pub fn set_gas_pedal_raw_val(&mut self, value: u8) {
        self.raw[5] = value;
    }
    /// Sets the value of `GasPedal`.
    #[inline(always)]
    pub fn set_gas_pedal(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 254_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: GasPedalRegenCruise::MESSAGE_ID,
            });
        }
        self.raw[5] = value;
        Ok(())
    }
    /// Returns the value of `GearShifter2NotUsed`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: GMLAN, NEO
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn gear_shifter2_not_used(&self) -> u8 {
        self.gear_shifter2_not_used_raw_val()
    }
    /// Returns the raw value of `GearShifter2NotUsed`.
    ///
    /// - Start bit: 55
    /// - Signal size: 8 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn gear_shifter2_not_used_raw_val(&self) -> u8 {
        self.raw[6]
    }
    /// Sets the raw value of `GearShifter2NotUsed`.
    #[inline(always)]
    pub fn set_gear_shifter2_not_used_raw_val(&mut self, value: u8) {
        self.raw[6] = value;
    }
    /// Sets the value of `GearShifter2NotUsed`.
    #[inline(always)]
    pub fn set_gear_shifter2_not_used(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 255_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: GasPedalRegenCruise::MESSAGE_ID,
            });
        }
        self.raw[6] = value;
        Ok(())
    }
}
#[allow(clippy::pedantic)]
impl core::convert::TryFrom<&[u8]> for GasPedalRegenCruise {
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
impl embedded_can::Frame for GasPedalRegenCruise {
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
/// Defined values for CruiseControlActive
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
pub enum GasPedalRegenCruiseCruiseControlActive {
    Active,
    Inactive,
    _Other(bool),
}
#[allow(clippy::pedantic)]
impl From<GasPedalRegenCruiseCruiseControlActive> for bool {
    fn from(val: GasPedalRegenCruiseCruiseControlActive) -> bool {
        match val {
            GasPedalRegenCruiseCruiseControlActive::Active => true,
            GasPedalRegenCruiseCruiseControlActive::Inactive => false,
            GasPedalRegenCruiseCruiseControlActive::_Other(x) => x,
        }
    }
}
/// BrakePedal
///
/// - Standard ID: 0 (0x0)
/// - Size: 2 bytes
/// - Transmitter: GMLAN
#[allow(clippy::pedantic)]
#[derive(Clone, Copy)]
pub struct BrakePedal {
    raw: [u8; 2],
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
impl BrakePedal {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(StandardId::new(0x0).unwrap());
    pub const MESSAGE_SIZE: usize = 2;
    pub const BRAKE_LEVEL_MIN: u8 = 0_u8;
    pub const BRAKE_LEVEL_MAX: u8 = 3_u8;
    pub const BRAKE_SENSOR_MIN: u8 = 0_u8;
    pub const BRAKE_SENSOR_MAX: u8 = 255_u8;
    /// Constructs a new `BrakePedal` message from values.
    pub fn new(brake_level: u8, brake_sensor: u8) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 2] };
        res.set_brake_level(brake_level)?;
        res.set_brake_sensor(brake_sensor)?;
        Ok(res)
    }
    /// Returns the raw `BrakePedal` message payload.
    pub fn raw(&self) -> &[u8; 2] {
        &self.raw
    }
    /// Returns the value of `BrakeLevel`.
    ///
    /// - Min: 0
    /// - Max: 3
    /// - Unit: Not specified
    /// - Receivers: NEO
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn brake_level(&self) -> u8 {
        self.brake_level_raw_val()
    }
    /// Returns the raw value of `BrakeLevel`.
    ///
    /// - Start bit: 2
    /// - Signal size: 2 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn brake_level_raw_val(&self) -> u8 {
        (self.raw[0] >> 1) & 0x03
    }
    /// Sets the raw value of `BrakeLevel`.
    #[inline(always)]
    pub fn set_brake_level_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0xf9) | ((value << 1) & 0x06);
    }
    /// Sets the value of `BrakeLevel`.
    #[inline(always)]
    pub fn set_brake_level(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 3_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: BrakePedal::MESSAGE_ID,
            });
        }
        self.raw[0] = (self.raw[0] & 0xf9) | ((value << 1) & 0x06);
        Ok(())
    }
    /// Returns the value of `BrakeSensor`.
    ///
    /// - Min: 0
    /// - Max: 255
    /// - Unit: Not specified
    /// - Receivers: NEO
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn brake_sensor(&self) -> u8 {
        self.brake_sensor_raw_val()
    }
    /// Returns the raw value of `BrakeSensor`.
    ///
    /// - Start bit: 15
    /// - Signal size: 8 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn brake_sensor_raw_val(&self) -> u8 {
        self.raw[1]
    }
    /// Sets the raw value of `BrakeSensor`.
    #[inline(always)]
    pub fn set_brake_sensor_raw_val(&mut self, value: u8) {
        self.raw[1] = value;
    }
    /// Sets the value of `BrakeSensor`.
    #[inline(always)]
    pub fn set_brake_sensor(&mut self, value: u8) -> Result<(), CanError> {
        if value < 0_u8 || 255_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: BrakePedal::MESSAGE_ID,
            });
        }
        self.raw[1] = value;
        Ok(())
    }
}
#[allow(clippy::pedantic)]
impl core::convert::TryFrom<&[u8]> for BrakePedal {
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
#[allow(clippy::pedantic)]
impl embedded_can::Frame for BrakePedal {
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
/// Defined values for DriverDoorOpened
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
pub enum BrakePedalDriverDoorOpened {
    Opened,
    Closed,
    _Other(bool),
}
#[allow(clippy::pedantic)]
impl From<BrakePedalDriverDoorOpened> for bool {
    fn from(val: BrakePedalDriverDoorOpened) -> bool {
        match val {
            BrakePedalDriverDoorOpened::Opened => true,
            BrakePedalDriverDoorOpened::Closed => false,
            BrakePedalDriverDoorOpened::_Other(x) => x,
        }
    }
}
/// WheelSpeed
///
/// - Standard ID: 32768 (0x8000)
/// - Size: 8 bytes
/// - Transmitter: GMLAN
#[allow(clippy::pedantic)]
#[derive(Clone, Copy)]
pub struct WheelSpeed {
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
impl WheelSpeed {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x8000).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 8;
    pub const WHEEL_SPEED_FL_MIN: f32 = 0_f32;
    pub const WHEEL_SPEED_FL_MAX: f32 = 70_f32;
    pub const WHEEL_SPEED_FR_MIN: f32 = 0_f32;
    pub const WHEEL_SPEED_FR_MAX: f32 = 70_f32;
    pub const WHEEL_SPEED_RL_MIN: f32 = 0_f32;
    pub const WHEEL_SPEED_RL_MAX: f32 = 70_f32;
    pub const WHEEL_SPEED_RR_MIN: f32 = 0_f32;
    pub const WHEEL_SPEED_RR_MAX: f32 = 70_f32;
    /// Constructs a new `WheelSpeed` message from values.
    pub fn new(
        wheel_speed_fl: f32,
        wheel_speed_fr: f32,
        wheel_speed_rl: f32,
        wheel_speed_rr: f32,
    ) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_wheel_speed_fl(wheel_speed_fl)?;
        res.set_wheel_speed_fr(wheel_speed_fr)?;
        res.set_wheel_speed_rl(wheel_speed_rl)?;
        res.set_wheel_speed_rr(wheel_speed_rr)?;
        Ok(res)
    }
    /// Returns the raw `WheelSpeed` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `WheelSpeedFL`.
    ///
    /// - Min: 0
    /// - Max: 70
    /// - Unit: "yd/s"
    /// - Receivers: NEO
    /// - Factor: 0.01
    /// - Offset: 0
    #[inline(always)]
    pub fn wheel_speed_fl(&self) -> f32 {
        let signal = (u16::from(self.raw[0]) << 8) | u16::from(self.raw[1]);
        let factor = 0.01_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `WheelSpeedFL`.
    ///
    /// - Start bit: 7
    /// - Signal size: 16 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn wheel_speed_fl_raw_val(&self) -> u16 {
        (u16::from(self.raw[0]) << 8) | u16::from(self.raw[1])
    }
    /// Sets the raw value of `WheelSpeedFL`.
    #[inline(always)]
    pub fn set_wheel_speed_fl_raw_val(&mut self, value: u16) {
        self.raw[0] = (value >> 8).to_le_bytes()[0];
        self.raw[1] = value.to_le_bytes()[0];
    }
    /// Sets the value of `WheelSpeedFL`.
    #[inline(always)]
    pub fn set_wheel_speed_fl(&mut self, value: f32) -> Result<(), CanError> {
        if value < 0_f32 || 70_f32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: WheelSpeed::MESSAGE_ID,
            });
        }
        let factor = 0.01_f32;
        let offset = 0_f32;
        let value = (value - offset) / factor;
        if !(value > -1_f32 && value < 65536_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: WheelSpeed::MESSAGE_ID,
            });
        }
        let value = value as u16;
        self.raw[0] = (value >> 8).to_le_bytes()[0];
        self.raw[1] = value.to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `WheelSpeedFR`.
    ///
    /// - Min: 0
    /// - Max: 70
    /// - Unit: "yd/s"
    /// - Receivers: NEO
    /// - Factor: 0.01
    /// - Offset: 0
    #[inline(always)]
    pub fn wheel_speed_fr(&self) -> f32 {
        let signal = (u16::from(self.raw[4]) << 8) | u16::from(self.raw[5]);
        let factor = 0.01_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `WheelSpeedFR`.
    ///
    /// - Start bit: 39
    /// - Signal size: 16 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn wheel_speed_fr_raw_val(&self) -> u16 {
        (u16::from(self.raw[4]) << 8) | u16::from(self.raw[5])
    }
    /// Sets the raw value of `WheelSpeedFR`.
    #[inline(always)]
    pub fn set_wheel_speed_fr_raw_val(&mut self, value: u16) {
        self.raw[4] = (value >> 8).to_le_bytes()[0];
        self.raw[5] = value.to_le_bytes()[0];
    }
    /// Sets the value of `WheelSpeedFR`.
    #[inline(always)]
    pub fn set_wheel_speed_fr(&mut self, value: f32) -> Result<(), CanError> {
        if value < 0_f32 || 70_f32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: WheelSpeed::MESSAGE_ID,
            });
        }
        let factor = 0.01_f32;
        let offset = 0_f32;
        let value = (value - offset) / factor;
        if !(value > -1_f32 && value < 65536_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: WheelSpeed::MESSAGE_ID,
            });
        }
        let value = value as u16;
        self.raw[4] = (value >> 8).to_le_bytes()[0];
        self.raw[5] = value.to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `WheelSpeedRL`.
    ///
    /// - Min: 0
    /// - Max: 70
    /// - Unit: "yd/s"
    /// - Receivers: NEO
    /// - Factor: 0.01
    /// - Offset: 0
    #[inline(always)]
    pub fn wheel_speed_rl(&self) -> f32 {
        let signal = (u16::from(self.raw[2]) << 8) | u16::from(self.raw[3]);
        let factor = 0.01_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `WheelSpeedRL`.
    ///
    /// - Start bit: 23
    /// - Signal size: 16 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn wheel_speed_rl_raw_val(&self) -> u16 {
        (u16::from(self.raw[2]) << 8) | u16::from(self.raw[3])
    }
    /// Sets the raw value of `WheelSpeedRL`.
    #[inline(always)]
    pub fn set_wheel_speed_rl_raw_val(&mut self, value: u16) {
        self.raw[2] = (value >> 8).to_le_bytes()[0];
        self.raw[3] = value.to_le_bytes()[0];
    }
    /// Sets the value of `WheelSpeedRL`.
    #[inline(always)]
    pub fn set_wheel_speed_rl(&mut self, value: f32) -> Result<(), CanError> {
        if value < 0_f32 || 70_f32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: WheelSpeed::MESSAGE_ID,
            });
        }
        let factor = 0.01_f32;
        let offset = 0_f32;
        let value = (value - offset) / factor;
        if !(value > -1_f32 && value < 65536_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: WheelSpeed::MESSAGE_ID,
            });
        }
        let value = value as u16;
        self.raw[2] = (value >> 8).to_le_bytes()[0];
        self.raw[3] = value.to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `WheelSpeedRR`.
    ///
    /// - Min: 0
    /// - Max: 70
    /// - Unit: "yd/s"
    /// - Receivers: NEO
    /// - Factor: 0.01
    /// - Offset: 0
    #[inline(always)]
    pub fn wheel_speed_rr(&self) -> f32 {
        let signal = (u16::from(self.raw[6]) << 8) | u16::from(self.raw[7]);
        let factor = 0.01_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `WheelSpeedRR`.
    ///
    /// - Start bit: 55
    /// - Signal size: 16 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn wheel_speed_rr_raw_val(&self) -> u16 {
        (u16::from(self.raw[6]) << 8) | u16::from(self.raw[7])
    }
    /// Sets the raw value of `WheelSpeedRR`.
    #[inline(always)]
    pub fn set_wheel_speed_rr_raw_val(&mut self, value: u16) {
        self.raw[6] = (value >> 8).to_le_bytes()[0];
        self.raw[7] = value.to_le_bytes()[0];
    }
    /// Sets the value of `WheelSpeedRR`.
    #[inline(always)]
    pub fn set_wheel_speed_rr(&mut self, value: f32) -> Result<(), CanError> {
        if value < 0_f32 || 70_f32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: WheelSpeed::MESSAGE_ID,
            });
        }
        let factor = 0.01_f32;
        let offset = 0_f32;
        let value = (value - offset) / factor;
        if !(value > -1_f32 && value < 65536_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: WheelSpeed::MESSAGE_ID,
            });
        }
        let value = value as u16;
        self.raw[6] = (value >> 8).to_le_bytes()[0];
        self.raw[7] = value.to_le_bytes()[0];
        Ok(())
    }
}
#[allow(clippy::pedantic)]
impl core::convert::TryFrom<&[u8]> for WheelSpeed {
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
impl embedded_can::Frame for WheelSpeed {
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
/// VehicleSpeed
///
/// - Standard ID: 0 (0x0)
/// - Size: 8 bytes
/// - Transmitter: GMLAN
#[allow(clippy::pedantic)]
#[derive(Clone, Copy)]
pub struct VehicleSpeed {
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
impl VehicleSpeed {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(StandardId::new(0x0).unwrap());
    pub const MESSAGE_SIZE: usize = 8;
    pub const VEHICLE_SPEED1_MIN: f32 = 0_f32;
    pub const VEHICLE_SPEED1_MAX: f32 = 100_f32;
    pub const VEHICLE_SPEED2_MIN: f32 = 0_f32;
    pub const VEHICLE_SPEED2_MAX: f32 = 100_f32;
    /// Constructs a new `VehicleSpeed` message from values.
    pub fn new(vehicle_speed1: f32, vehicle_speed2: f32) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_vehicle_speed1(vehicle_speed1)?;
        res.set_vehicle_speed2(vehicle_speed2)?;
        Ok(res)
    }
    /// Returns the raw `VehicleSpeed` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `VehicleSpeed1`.
    ///
    /// - Min: 0
    /// - Max: 100
    /// - Unit: "mph"
    /// - Receivers: NEO
    /// - Factor: 0.01
    /// - Offset: 0
    #[inline(always)]
    pub fn vehicle_speed1(&self) -> f32 {
        let signal = (u16::from(self.raw[0]) << 8) | u16::from(self.raw[1]);
        let factor = 0.01_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `VehicleSpeed1`.
    ///
    /// - Start bit: 7
    /// - Signal size: 16 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn vehicle_speed1_raw_val(&self) -> u16 {
        (u16::from(self.raw[0]) << 8) | u16::from(self.raw[1])
    }
    /// Sets the raw value of `VehicleSpeed1`.
    #[inline(always)]
    pub fn set_vehicle_speed1_raw_val(&mut self, value: u16) {
        self.raw[0] = (value >> 8).to_le_bytes()[0];
        self.raw[1] = value.to_le_bytes()[0];
    }
    /// Sets the value of `VehicleSpeed1`.
    #[inline(always)]
    pub fn set_vehicle_speed1(&mut self, value: f32) -> Result<(), CanError> {
        if value < 0_f32 || 100_f32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: VehicleSpeed::MESSAGE_ID,
            });
        }
        let factor = 0.01_f32;
        let offset = 0_f32;
        let value = (value - offset) / factor;
        if !(value > -1_f32 && value < 65536_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: VehicleSpeed::MESSAGE_ID,
            });
        }
        let value = value as u16;
        self.raw[0] = (value >> 8).to_le_bytes()[0];
        self.raw[1] = value.to_le_bytes()[0];
        Ok(())
    }
    /// Returns the value of `VehicleSpeed2`.
    ///
    /// - Min: 0
    /// - Max: 100
    /// - Unit: "mph"
    /// - Receivers: NEO
    /// - Factor: 0.01
    /// - Offset: 0
    #[inline(always)]
    pub fn vehicle_speed2(&self) -> f32 {
        let signal = (u16::from(self.raw[4]) << 8) | u16::from(self.raw[5]);
        let factor = 0.01_f32;
        let offset = 0_f32;
        (signal as f32) * factor + offset
    }
    /// Returns the raw value of `VehicleSpeed2`.
    ///
    /// - Start bit: 39
    /// - Signal size: 16 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn vehicle_speed2_raw_val(&self) -> u16 {
        (u16::from(self.raw[4]) << 8) | u16::from(self.raw[5])
    }
    /// Sets the raw value of `VehicleSpeed2`.
    #[inline(always)]
    pub fn set_vehicle_speed2_raw_val(&mut self, value: u16) {
        self.raw[4] = (value >> 8).to_le_bytes()[0];
        self.raw[5] = value.to_le_bytes()[0];
    }
    /// Sets the value of `VehicleSpeed2`.
    #[inline(always)]
    pub fn set_vehicle_speed2(&mut self, value: f32) -> Result<(), CanError> {
        if value < 0_f32 || 100_f32 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: VehicleSpeed::MESSAGE_ID,
            });
        }
        let factor = 0.01_f32;
        let offset = 0_f32;
        let value = (value - offset) / factor;
        if !(value > -1_f32 && value < 65536_f32) {
            return Err(CanError::ParameterOutOfRange {
                message_id: VehicleSpeed::MESSAGE_ID,
            });
        }
        let value = value as u16;
        self.raw[4] = (value >> 8).to_le_bytes()[0];
        self.raw[5] = value.to_le_bytes()[0];
        Ok(())
    }
}
#[allow(clippy::pedantic)]
impl core::convert::TryFrom<&[u8]> for VehicleSpeed {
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
impl embedded_can::Frame for VehicleSpeed {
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
/// Defined values for DriverDoorOpened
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
pub enum VehicleSpeedDriverDoorOpened {
    Opened,
    Closed,
    _Other(bool),
}
#[allow(clippy::pedantic)]
impl From<VehicleSpeedDriverDoorOpened> for bool {
    fn from(val: VehicleSpeedDriverDoorOpened) -> bool {
        match val {
            VehicleSpeedDriverDoorOpened::Opened => true,
            VehicleSpeedDriverDoorOpened::Closed => false,
            VehicleSpeedDriverDoorOpened::_Other(x) => x,
        }
    }
}
/// CruiseButtons
///
/// - Standard ID: 32768 (0x8000)
/// - Size: 3 bytes
/// - Transmitter: GMLAN
#[allow(clippy::pedantic)]
#[derive(Clone, Copy)]
pub struct CruiseButtons {
    raw: [u8; 3],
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
impl CruiseButtons {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x8000).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 3;
    pub const CRUISE_BUTTONS_MIN: u8 = 0_u8;
    pub const CRUISE_BUTTONS_MAX: u8 = 12_u8;
    /// Constructs a new `CruiseButtons` message from values.
    pub fn new(cruise_buttons: CruiseButtonsCruiseButtons) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 3] };
        res.set_cruise_buttons(cruise_buttons)?;
        Ok(res)
    }
    /// Returns the raw `CruiseButtons` message payload.
    pub fn raw(&self) -> &[u8; 3] {
        &self.raw
    }
    /// Returns the value of `CruiseButtons`.
    ///
    /// - Min: 0
    /// - Max: 12
    /// - Unit: Not specified
    /// - Receivers: NEO
    #[inline(always)]
    pub fn cruise_buttons(&self) -> CruiseButtonsCruiseButtons {
        let signal = (self.raw[0] >> 1) & 0x07;
        match signal {
            6 => CruiseButtonsCruiseButtons::Cancel,
            5 => CruiseButtonsCruiseButtons::Main,
            3 => CruiseButtonsCruiseButtons::Set,
            2 => CruiseButtonsCruiseButtons::Resume,
            1 => CruiseButtonsCruiseButtons::None,
            _ => CruiseButtonsCruiseButtons::_Other(self.cruise_buttons_phys_val()),
        }
    }
    #[inline(always)]
    fn cruise_buttons_phys_val(&self) -> u8 {
        self.cruise_buttons_raw_val()
    }
    /// Returns the raw value of `CruiseButtons`.
    ///
    /// - Start bit: 3
    /// - Signal size: 3 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn cruise_buttons_raw_val(&self) -> u8 {
        (self.raw[0] >> 1) & 0x07
    }
    /// Sets the raw value of `CruiseButtons`.
    #[inline(always)]
    pub fn set_cruise_buttons_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0xf1) | ((value << 1) & 0x0e);
    }
    /// Sets the value of `CruiseButtons`.
    #[inline(always)]
    pub fn set_cruise_buttons(
        &mut self,
        value: CruiseButtonsCruiseButtons,
    ) -> Result<(), CanError> {
        let value = u8::from(value);
        if value < 0_u8 || 12_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: CruiseButtons::MESSAGE_ID,
            });
        }
        if !(0..=7).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: CruiseButtons::MESSAGE_ID,
            });
        }
        self.raw[0] = (self.raw[0] & 0xf1) | ((value << 1) & 0x0e);
        Ok(())
    }
}
#[allow(clippy::pedantic)]
impl core::convert::TryFrom<&[u8]> for CruiseButtons {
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
#[allow(clippy::pedantic)]
impl embedded_can::Frame for CruiseButtons {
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
/// CruiseButtons2
///
/// - Standard ID: 24576 (0x6000)
/// - Size: 1 bytes
/// - Transmitter: GMLAN
#[allow(clippy::pedantic)]
#[derive(Clone, Copy)]
pub struct CruiseButtons2 {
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
impl CruiseButtons2 {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(
        StandardId::new(0x6000).unwrap(),
    );
    pub const MESSAGE_SIZE: usize = 1;
    pub const LKA_GAP_BUTTON_MIN: u8 = 0_u8;
    pub const LKA_GAP_BUTTON_MAX: u8 = 2_u8;
    /// Constructs a new `CruiseButtons2` message from values.
    pub fn new(lka_gap_button: CruiseButtons2LkaGapButton) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 1] };
        res.set_lka_gap_button(lka_gap_button)?;
        Ok(res)
    }
    /// Returns the raw `CruiseButtons2` message payload.
    pub fn raw(&self) -> &[u8; 1] {
        &self.raw
    }
    /// Returns the value of `LKAGapButton`.
    ///
    /// - Min: 0
    /// - Max: 2
    /// - Unit: Not specified
    /// - Receivers: NEO
    #[inline(always)]
    pub fn lka_gap_button(&self) -> CruiseButtons2LkaGapButton {
        let signal = self.raw[0] & 0x03;
        match signal {
            2 => CruiseButtons2LkaGapButton::X(2),
            1 => CruiseButtons2LkaGapButton::X(1),
            0 => CruiseButtons2LkaGapButton::None,
            _ => CruiseButtons2LkaGapButton::_Other(self.lka_gap_button_phys_val()),
        }
    }
    #[inline(always)]
    fn lka_gap_button_phys_val(&self) -> u8 {
        self.lka_gap_button_raw_val()
    }
    /// Returns the raw value of `LKAGapButton`.
    ///
    /// - Start bit: 1
    /// - Signal size: 2 bits
    /// - Byte order: BigEndian
    /// - Value type: Unsigned
    #[inline(always)]
    pub fn lka_gap_button_raw_val(&self) -> u8 {
        self.raw[0] & 0x03
    }
    /// Sets the raw value of `LKAGapButton`.
    #[inline(always)]
    pub fn set_lka_gap_button_raw_val(&mut self, value: u8) {
        self.raw[0] = (self.raw[0] & 0xfc) | (value & 0x03);
    }
    /// Sets the value of `LKAGapButton`.
    #[inline(always)]
    pub fn set_lka_gap_button(
        &mut self,
        value: CruiseButtons2LkaGapButton,
    ) -> Result<(), CanError> {
        let value = u8::from(value);
        if value < 0_u8 || 2_u8 < value {
            return Err(CanError::ParameterOutOfRange {
                message_id: CruiseButtons2::MESSAGE_ID,
            });
        }
        self.raw[0] = (self.raw[0] & 0xfc) | (value & 0x03);
        Ok(())
    }
}
#[allow(clippy::pedantic)]
impl core::convert::TryFrom<&[u8]> for CruiseButtons2 {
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
impl embedded_can::Frame for CruiseButtons2 {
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
/// Defined values for LKAGapButton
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
pub enum CruiseButtons2LkaGapButton {
    X(u8),
    None,
    _Other(u8),
}
#[allow(clippy::pedantic)]
impl From<CruiseButtons2LkaGapButton> for u8 {
    fn from(val: CruiseButtons2LkaGapButton) -> u8 {
        match val {
            CruiseButtons2LkaGapButton::X(v) => v,
            CruiseButtons2LkaGapButton::None => 0,
            CruiseButtons2LkaGapButton::_Other(x) => x,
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
