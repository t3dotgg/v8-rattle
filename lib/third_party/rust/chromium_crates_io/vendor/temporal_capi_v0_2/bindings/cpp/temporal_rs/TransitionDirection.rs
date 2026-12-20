// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/TransitionDirection.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/TransitionDirection.hpp

pub type capi_TransitionDirection = u32;
pub const TransitionDirection_Next: capi_TransitionDirection = 0;
pub const TransitionDirection_Previous: capi_TransitionDirection = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_TransitionDirection {
    pub value: TransitionDirection_Value,
}

pub type TransitionDirection_Value = u32;
impl temporal_rs_TransitionDirection {
    pub const Next: TransitionDirection_Value = 0;
    pub const Previous: TransitionDirection_Value = 1;

    #[inline]
    pub unsafe fn new() -> Self { Self { value: Self::Next } }

    /// Implicit conversions between enum and ::Value
    #[inline]
    pub unsafe fn new_Value(v: TransitionDirection_Value) -> Self { Self { value: v } }

    #[inline]
    pub unsafe fn AsFFI(self) -> capi_TransitionDirection { self.value }
}
