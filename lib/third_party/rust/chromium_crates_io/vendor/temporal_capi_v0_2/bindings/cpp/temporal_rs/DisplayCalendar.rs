// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/DisplayCalendar.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/DisplayCalendar.hpp

pub type capi_DisplayCalendar = u32;
pub const DisplayCalendar_Auto: capi_DisplayCalendar = 0;
pub const DisplayCalendar_Always: capi_DisplayCalendar = 1;
pub const DisplayCalendar_Never: capi_DisplayCalendar = 2;
pub const DisplayCalendar_Critical: capi_DisplayCalendar = 3;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_DisplayCalendar {
    pub value: DisplayCalendar_Value,
}

pub type DisplayCalendar_Value = u32;
impl temporal_rs_DisplayCalendar {
    pub const Auto: DisplayCalendar_Value = 0;
    pub const Always: DisplayCalendar_Value = 1;
    pub const Never: DisplayCalendar_Value = 2;
    pub const Critical: DisplayCalendar_Value = 3;

    #[inline]
    pub unsafe fn new() -> Self { Self { value: Self::Auto } }

    /// Implicit conversions between enum and ::Value
    #[inline]
    pub unsafe fn new_Value(v: DisplayCalendar_Value) -> Self { Self { value: v } }

    #[inline]
    pub unsafe fn AsFFI(self) -> capi_DisplayCalendar { self.value }
}
