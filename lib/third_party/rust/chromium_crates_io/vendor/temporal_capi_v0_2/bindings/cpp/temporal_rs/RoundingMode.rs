// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/RoundingMode.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/RoundingMode.hpp

use crate::include::v8_maybe::New;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub type CapiRoundingMode = u32;
pub const ROUNDING_MODE_CEIL: CapiRoundingMode = 0;
pub const ROUNDING_MODE_FLOOR: CapiRoundingMode = 1;
pub const ROUNDING_MODE_EXPAND: CapiRoundingMode = 2;
pub const ROUNDING_MODE_TRUNC: CapiRoundingMode = 3;
pub const ROUNDING_MODE_HALF_CEIL: CapiRoundingMode = 4;
pub const ROUNDING_MODE_HALF_FLOOR: CapiRoundingMode = 5;
pub const ROUNDING_MODE_HALF_EXPAND: CapiRoundingMode = 6;
pub const ROUNDING_MODE_HALF_TRUNC: CapiRoundingMode = 7;
pub const ROUNDING_MODE_HALF_EVEN: CapiRoundingMode = 8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RoundingModeOption {
    pub ok: CapiRoundingMode,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RoundingMode {
    pub value: RoundingModeValue,
}

pub type RoundingModeValue = u32;
impl RoundingMode {
    pub const CEIL: RoundingModeValue = 0;
    pub const FLOOR: RoundingModeValue = 1;
    pub const EXPAND: RoundingModeValue = 2;
    pub const TRUNC: RoundingModeValue = 3;
    pub const HALF_CEIL: RoundingModeValue = 4;
    pub const HALF_FLOOR: RoundingModeValue = 5;
    pub const HALF_EXPAND: RoundingModeValue = 6;
    pub const HALF_TRUNC: RoundingModeValue = 7;
    pub const HALF_EVEN: RoundingModeValue = 8;

    #[inline]
    pub unsafe fn new() -> Self { Self { value: Self::CEIL } }

    /// Implicit conversions between enum and ::Value
    #[inline]
    pub unsafe fn from_rounding_mode_value(v: RoundingModeValue) -> Self { Self { value: v } }
}

rt::forward!(RoundingMode as New: new() -> Self = Self::new);

impl RoundingMode {
    #[inline]
    pub unsafe fn as_ffi(self) -> CapiRoundingMode { self.value }
}
