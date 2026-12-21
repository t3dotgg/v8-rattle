// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/DisplayTimeZone.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/DisplayTimeZone.hpp

use crate::include::v8_maybe::New;
use crate::lib::optional::NewWithNullMaybeType;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub type CapiDisplayTimeZone = u32;
pub const DISPLAY_TIME_ZONE_AUTO: CapiDisplayTimeZone = 0;
pub const DISPLAY_TIME_ZONE_NEVER: CapiDisplayTimeZone = 1;
pub const DISPLAY_TIME_ZONE_CRITICAL: CapiDisplayTimeZone = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisplayTimeZone {
    pub value: DisplayTimeZoneValue,
}

pub type DisplayTimeZoneValue = u32;
impl DisplayTimeZone {
    pub const AUTO: DisplayTimeZoneValue = 0;
    pub const NEVER: DisplayTimeZoneValue = 1;
    pub const CRITICAL: DisplayTimeZoneValue = 2;

    #[inline]
    pub unsafe fn new() -> Self { Self { value: Self::AUTO } }

    /// Implicit conversions between enum and ::Value
    #[inline]
    pub unsafe fn from_display_time_zone_value(v: DisplayTimeZoneValue) -> Self { Self { value: v } }
}

rt::forward!(DisplayTimeZone as New: new() -> Self = Self::new);
rt::forward!(DisplayTimeZone as NewWithNullMaybeType<DisplayTimeZoneValue>: new(v: DisplayTimeZoneValue) -> Self = Self::from_display_time_zone_value);

impl DisplayTimeZone {
    #[inline]
    pub unsafe fn as_ffi(self) -> CapiDisplayTimeZone { self.value }
}
