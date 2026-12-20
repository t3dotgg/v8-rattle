// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/RoundingMode.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/RoundingMode.hpp

pub type capi_RoundingMode = u32;
pub const RoundingMode_Ceil: capi_RoundingMode = 0;
pub const RoundingMode_Floor: capi_RoundingMode = 1;
pub const RoundingMode_Expand: capi_RoundingMode = 2;
pub const RoundingMode_Trunc: capi_RoundingMode = 3;
pub const RoundingMode_HalfCeil: capi_RoundingMode = 4;
pub const RoundingMode_HalfFloor: capi_RoundingMode = 5;
pub const RoundingMode_HalfExpand: capi_RoundingMode = 6;
pub const RoundingMode_HalfTrunc: capi_RoundingMode = 7;
pub const RoundingMode_HalfEven: capi_RoundingMode = 8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RoundingMode_option {
    pub ok: capi_RoundingMode,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_RoundingMode {
    pub value: RoundingMode_Value,
}

pub type RoundingMode_Value = u32;
impl temporal_rs_RoundingMode {
    pub const Ceil: RoundingMode_Value = 0;
    pub const Floor: RoundingMode_Value = 1;
    pub const Expand: RoundingMode_Value = 2;
    pub const Trunc: RoundingMode_Value = 3;
    pub const HalfCeil: RoundingMode_Value = 4;
    pub const HalfFloor: RoundingMode_Value = 5;
    pub const HalfExpand: RoundingMode_Value = 6;
    pub const HalfTrunc: RoundingMode_Value = 7;
    pub const HalfEven: RoundingMode_Value = 8;

    #[inline]
    pub unsafe fn new() -> Self { Self { value: Self::Ceil } }

    /// Implicit conversions between enum and ::Value
    #[inline]
    pub unsafe fn new_Value(v: RoundingMode_Value) -> Self { Self { value: v } }

    #[inline]
    pub unsafe fn AsFFI(self) -> capi_RoundingMode { self.value }
}
