// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Disambiguation.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Disambiguation.hpp

pub type capi_Disambiguation = u32;
pub const Disambiguation_Compatible: capi_Disambiguation = 0;
pub const Disambiguation_Earlier: capi_Disambiguation = 1;
pub const Disambiguation_Later: capi_Disambiguation = 2;
pub const Disambiguation_Reject: capi_Disambiguation = 3;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Disambiguation_option {
    pub ok: capi_Disambiguation,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Disambiguation {
    pub value: Disambiguation_Value,
}

pub type Disambiguation_Value = u32;
impl temporal_rs_Disambiguation {
    pub const Compatible: Disambiguation_Value = 0;
    pub const Earlier: Disambiguation_Value = 1;
    pub const Later: Disambiguation_Value = 2;
    pub const Reject: Disambiguation_Value = 3;

    #[inline]
    pub unsafe fn new() -> Self { Self { value: Self::Compatible } }

    /// Implicit conversions between enum and ::Value
    #[inline]
    pub unsafe fn new_Value(v: Disambiguation_Value) -> Self { Self { value: v } }

    #[inline]
    pub unsafe fn AsFFI(self) -> capi_Disambiguation { self.value }
}
