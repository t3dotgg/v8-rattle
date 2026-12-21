// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Unit.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Unit.hpp

use crate::lib::optional::NewWithNullMaybeType;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub type CapiUnit = u32;
pub const UNIT_AUTO: CapiUnit = 0;
pub const UNIT_NANOSECOND: CapiUnit = 1;
pub const UNIT_MICROSECOND: CapiUnit = 2;
pub const UNIT_MILLISECOND: CapiUnit = 3;
pub const UNIT_SECOND: CapiUnit = 4;
pub const UNIT_MINUTE: CapiUnit = 5;
pub const UNIT_HOUR: CapiUnit = 6;
pub const UNIT_DAY: CapiUnit = 7;
pub const UNIT_WEEK: CapiUnit = 8;
pub const UNIT_MONTH: CapiUnit = 9;
pub const UNIT_YEAR: CapiUnit = 10;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnitOption {
    pub ok: CapiUnit,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Unit {
    pub value: UnitValue,
}

pub type UnitValue = u32;
impl Unit {
    pub const AUTO: UnitValue = 0;
    pub const NANOSECOND: UnitValue = 1;
    pub const MICROSECOND: UnitValue = 2;
    pub const MILLISECOND: UnitValue = 3;
    pub const SECOND: UnitValue = 4;
    pub const MINUTE: UnitValue = 5;
    pub const HOUR: UnitValue = 6;
    pub const DAY: UnitValue = 7;
    pub const WEEK: UnitValue = 8;
    pub const MONTH: UnitValue = 9;
    pub const YEAR: UnitValue = 10;

    /// Implicit conversions between enum and ::Value
    #[inline]
    pub unsafe fn new(v: UnitValue) -> Self { Self { value: v } }

    #[inline]
    pub unsafe fn to_unit_value(self) -> UnitValue { self.value }
}

rt::forward!(Unit as NewWithNullMaybeType<UnitValue>: new(v: UnitValue) -> Self = Self::new);

impl Unit {
    #[inline]
    pub unsafe fn as_ffi(self) -> CapiUnit { self.value }
}
