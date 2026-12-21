// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/TransitionDirection.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/TransitionDirection.hpp

use crate::include::v8_maybe::New;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub type CapiTransitionDirection = u32;
pub const TRANSITION_DIRECTION_NEXT: CapiTransitionDirection = 0;
pub const TRANSITION_DIRECTION_PREVIOUS: CapiTransitionDirection = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionDirection {
    pub value: TransitionDirectionValue,
}

pub type TransitionDirectionValue = u32;
impl TransitionDirection {
    pub const NEXT: TransitionDirectionValue = 0;
    pub const PREVIOUS: TransitionDirectionValue = 1;

    #[inline]
    pub unsafe fn new() -> Self { Self { value: Self::NEXT } }

    /// Implicit conversions between enum and ::Value
    #[inline]
    pub unsafe fn from_transition_direction_value(v: TransitionDirectionValue) -> Self { Self { value: v } }
}

rt::forward!(TransitionDirection as New: new() -> Self = Self::new);

impl TransitionDirection {
    #[inline]
    pub unsafe fn as_ffi(self) -> CapiTransitionDirection { self.value }
}
