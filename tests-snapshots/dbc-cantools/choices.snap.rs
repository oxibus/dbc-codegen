/// The name of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_NAME: &str = "choices";
/// The version of the DBC file this code was generated from
#[allow(dead_code)]
pub const DBC_FILE_VERSION: &str = "";
#[allow(unused_imports)]
use embedded_can::{Id, StandardId, ExtendedId};
/// All messages
#[derive(Clone, Copy)]
pub enum Messages {
    /// Foo
    Foo(Foo),
}
impl Messages {
    /// Read message from CAN frame
    #[inline(never)]
    pub fn from_can_message(id: Id, payload: &[u8]) -> Result<Self, CanError> {
        let res = match id {
            Foo::MESSAGE_ID => Messages::Foo(Foo::try_from(payload)?),
            id => return Err(CanError::UnknownMessageId(id)),
        };
        Ok(res)
    }
}
/// Foo
///
/// - Standard ID: 0 (0x0)
/// - Size: 8 bytes
#[derive(Clone, Copy)]
pub struct Foo {
    raw: [u8; 8],
}
impl Foo {
    pub const MESSAGE_ID: embedded_can::Id = Id::Standard(StandardId::new(0x0).unwrap());
    pub const MESSAGE_SIZE: usize = 8;
    pub const FOO_MIN: i8 = -128_i8;
    pub const FOO_MAX: i8 = 127_i8;
    /// Constructs a new `Foo` message from values.
    pub fn new(foo: FooFoo) -> Result<Self, CanError> {
        let mut res = Self { raw: [0x00; 8] };
        res.set_foo(foo)?;
        Ok(res)
    }
    /// Returns the raw `Foo` message payload.
    pub fn raw(&self) -> &[u8; 8] {
        &self.raw
    }
    /// Returns the value of `Foo`.
    ///
    /// - Min: -128
    /// - Max: 127
    /// - Unit: Not specified
    /// - Receivers: Vector__XXX
    #[inline(always)]
    pub fn foo(&self) -> FooFoo {
        match self.foo_raw_val() {
            v @ (5 | 6) => FooFoo::Reserved(v),
            4 => FooFoo::Unused2,
            v @ (2 | 3) => FooFoo::Unused(v),
            1 => FooFoo::XÄ,
            0 => FooFoo::WithSpace,
            -5 => FooFoo::ANegativeValue,
            _ => FooFoo::Other(self.foo_phys_val()),
        }
    }
    /// Returns the physical value of `Foo`, even if the raw value has a description.
    ///
    /// - Factor: 1
    /// - Offset: 0
    #[inline(always)]
    pub fn foo_phys_val(&self) -> i8 {
        self.foo_raw_val()
    }
    /// Returns the raw value of `Foo`.
    ///
    /// - Start bit: 0
    /// - Signal size: 8 bits
    /// - Byte order: LittleEndian
    /// - Value type: Signed
    #[inline(always)]
    pub fn foo_raw_val(&self) -> i8 {
        self.raw[0].cast_signed()
    }
    /// Sets the raw value of `Foo`.
    #[inline(always)]
    pub fn set_foo_raw_val(&mut self, value: i8) {
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value;
    }
    /// Sets the value of `Foo`.
    #[inline(always)]
    pub fn set_foo(&mut self, value: FooFoo) -> Result<(), CanError> {
        let value = match value {
            FooFoo::Reserved(v @ (5 | 6)) => v,
            FooFoo::Reserved(_) => {
                return Err(CanError::ParameterOutOfRange {
                    message_id: Foo::MESSAGE_ID,
                    signal: Some("Foo"),
                });
            }
            FooFoo::Unused2 => 4,
            FooFoo::Unused(v @ (2 | 3)) => v,
            FooFoo::Unused(_) => {
                return Err(CanError::ParameterOutOfRange {
                    message_id: Foo::MESSAGE_ID,
                    signal: Some("Foo"),
                });
            }
            FooFoo::XÄ => 1,
            FooFoo::WithSpace => 0,
            FooFoo::ANegativeValue => -5,
            FooFoo::Other(v) => return self.set_foo_phys_val(v),
        };
        self.set_foo_raw_val(value);
        Ok(())
    }
    /// Sets the physical value of `Foo`.
    #[inline(always)]
    pub fn set_foo_phys_val(&mut self, value: i8) -> Result<(), CanError> {
        if !(-128_i8..=127_i8).contains(&value) {
            return Err(CanError::ParameterOutOfRange {
                message_id: Foo::MESSAGE_ID,
                signal: Some("Foo"),
            });
        }
        let value = u8::from_ne_bytes(value.to_ne_bytes());
        self.raw[0] = value;
        Ok(())
    }
}
impl core::convert::TryFrom<&[u8]> for Foo {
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
impl embedded_can::Frame for Foo {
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
/// Defined values for Foo
#[derive(Clone, Copy, PartialEq)]
pub enum FooFoo {
    /// The raw value, because several values have this description.
    Reserved(i8),
    Unused2,
    /// The raw value, because several values have this description.
    Unused(i8),
    XÄ,
    WithSpace,
    ANegativeValue,
    /// The physical value, if the raw value has no description.
    Other(i8),
}
impl From<FooFoo> for i8 {
    fn from(val: FooFoo) -> i8 {
        match val {
            FooFoo::Reserved(v) => v,
            FooFoo::Unused2 => 4,
            FooFoo::Unused(v) => v,
            FooFoo::XÄ => 1,
            FooFoo::WithSpace => 0,
            FooFoo::ANegativeValue => -5,
            FooFoo::Other(x) => x,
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
