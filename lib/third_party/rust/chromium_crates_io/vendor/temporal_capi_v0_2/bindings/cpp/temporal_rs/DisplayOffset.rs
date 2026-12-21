// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/DisplayOffset.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/DisplayOffset.hpp

use crate::include::v8_maybe::New;
use crate::lib::optional::NewWithNullMaybeType;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub type CapiDisplayOffset = u32;
pub const DISPLAY_OFFSET_AUTO: CapiDisplayOffset = 0;
pub const DISPLAY_OFFSET_NEVER: CapiDisplayOffset = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisplayOffset {
    pub value: DisplayOffsetValue,
}

pub type DisplayOffsetValue = u32;
impl DisplayOffset {
    pub const AUTO: DisplayOffsetValue = 0;
    pub const NEVER: DisplayOffsetValue = 1;

    #[inline]
    pub unsafe fn new() -> Self { Self { value: Self::AUTO } }

    /// Implicit conversions between enum and ::Value
    #[inline]
    pub unsafe fn from_display_offset_value(v: DisplayOffsetValue) -> Self { Self { value: v } }
}

rt::forward!(DisplayOffset as New: new() -> Self = Self::new);
rt::forward!(DisplayOffset as NewWithNullMaybeType<DisplayOffsetValue>: new(v: DisplayOffsetValue) -> Self = Self::from_display_offset_value);

impl DisplayOffset {
    #[inline]
    pub unsafe fn as_ffi(self) -> CapiDisplayOffset { self.value }
}
