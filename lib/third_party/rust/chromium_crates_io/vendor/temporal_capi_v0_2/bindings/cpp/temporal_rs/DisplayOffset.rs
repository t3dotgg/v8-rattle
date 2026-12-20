// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/DisplayOffset.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/DisplayOffset.hpp

pub type capi_DisplayOffset = u32;
pub const DisplayOffset_Auto: capi_DisplayOffset = 0;
pub const DisplayOffset_Never: capi_DisplayOffset = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_DisplayOffset {
    pub value: DisplayOffset_Value,
}

pub type DisplayOffset_Value = u32;
impl temporal_rs_DisplayOffset {
    pub const Auto: DisplayOffset_Value = 0;
    pub const Never: DisplayOffset_Value = 1;

    #[inline]
    pub unsafe fn new() -> Self { Self { value: Self::Auto } }

    /// Implicit conversions between enum and ::Value
    #[inline]
    pub unsafe fn new_Value(v: DisplayOffset_Value) -> Self { Self { value: v } }

    #[inline]
    pub unsafe fn AsFFI(self) -> capi_DisplayOffset { self.value }
}
