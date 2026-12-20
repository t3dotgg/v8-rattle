// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/DisplayTimeZone.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/DisplayTimeZone.hpp

pub type capi_DisplayTimeZone = u32;
pub const DisplayTimeZone_Auto: capi_DisplayTimeZone = 0;
pub const DisplayTimeZone_Never: capi_DisplayTimeZone = 1;
pub const DisplayTimeZone_Critical: capi_DisplayTimeZone = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_DisplayTimeZone {
    pub value: DisplayTimeZone_Value,
}

pub type DisplayTimeZone_Value = u32;
impl temporal_rs_DisplayTimeZone {
    pub const Auto: DisplayTimeZone_Value = 0;
    pub const Never: DisplayTimeZone_Value = 1;
    pub const Critical: DisplayTimeZone_Value = 2;

    #[inline]
    pub unsafe fn new() -> Self { Self { value: Self::Auto } }

    /// Implicit conversions between enum and ::Value
    #[inline]
    pub unsafe fn new_Value(v: DisplayTimeZone_Value) -> Self { Self { value: v } }

    #[inline]
    pub unsafe fn AsFFI(self) -> capi_DisplayTimeZone { self.value }
}
