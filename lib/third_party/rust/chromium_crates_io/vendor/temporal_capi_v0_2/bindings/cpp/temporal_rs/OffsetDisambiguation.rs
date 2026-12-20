// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/OffsetDisambiguation.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/OffsetDisambiguation.hpp

pub type capi_OffsetDisambiguation = u32;
pub const OffsetDisambiguation_Use: capi_OffsetDisambiguation = 0;
pub const OffsetDisambiguation_Prefer: capi_OffsetDisambiguation = 1;
pub const OffsetDisambiguation_Ignore: capi_OffsetDisambiguation = 2;
pub const OffsetDisambiguation_Reject: capi_OffsetDisambiguation = 3;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffsetDisambiguation_option {
    pub ok: capi_OffsetDisambiguation,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_OffsetDisambiguation {
    pub value: OffsetDisambiguation_Value,
}

pub type OffsetDisambiguation_Value = u32;
impl temporal_rs_OffsetDisambiguation {
    pub const Use: OffsetDisambiguation_Value = 0;
    pub const Prefer: OffsetDisambiguation_Value = 1;
    pub const Ignore: OffsetDisambiguation_Value = 2;
    pub const Reject: OffsetDisambiguation_Value = 3;

    #[inline]
    pub unsafe fn new() -> Self { Self { value: Self::Use } }

    /// Implicit conversions between enum and ::Value
    #[inline]
    pub unsafe fn new_Value(v: OffsetDisambiguation_Value) -> Self { Self { value: v } }

    #[inline]
    pub unsafe fn AsFFI(self) -> capi_OffsetDisambiguation { self.value }
}
