// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/DisplayCalendar.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/DisplayCalendar.hpp

use crate::include::v8_maybe::New;
use crate::lib::optional::NewWithNullMaybeType;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub type CapiDisplayCalendar = u32;
pub const DISPLAY_CALENDAR_AUTO: CapiDisplayCalendar = 0;
pub const DISPLAY_CALENDAR_ALWAYS: CapiDisplayCalendar = 1;
pub const DISPLAY_CALENDAR_NEVER: CapiDisplayCalendar = 2;
pub const DISPLAY_CALENDAR_CRITICAL: CapiDisplayCalendar = 3;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisplayCalendar {
    pub value: DisplayCalendarValue,
}

pub type DisplayCalendarValue = u32;
impl DisplayCalendar {
    pub const AUTO: DisplayCalendarValue = 0;
    pub const ALWAYS: DisplayCalendarValue = 1;
    pub const NEVER: DisplayCalendarValue = 2;
    pub const CRITICAL: DisplayCalendarValue = 3;

    #[inline]
    pub unsafe fn new() -> Self { Self { value: Self::AUTO } }

    /// Implicit conversions between enum and ::Value
    #[inline]
    pub unsafe fn from_display_calendar_value(v: DisplayCalendarValue) -> Self { Self { value: v } }
}

rt::forward!(DisplayCalendar as New: new() -> Self = Self::new);
rt::forward!(DisplayCalendar as NewWithNullMaybeType<DisplayCalendarValue>: new(v: DisplayCalendarValue) -> Self = Self::from_display_calendar_value);

impl DisplayCalendar {
    #[inline]
    pub unsafe fn as_ffi(self) -> CapiDisplayCalendar { self.value }
}
