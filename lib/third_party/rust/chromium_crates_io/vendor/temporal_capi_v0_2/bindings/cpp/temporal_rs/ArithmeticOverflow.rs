// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ArithmeticOverflow.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ArithmeticOverflow.hpp

pub type capi_ArithmeticOverflow = u32;
pub const ArithmeticOverflow_Constrain: capi_ArithmeticOverflow = 0;
pub const ArithmeticOverflow_Reject: capi_ArithmeticOverflow = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArithmeticOverflow_option {
    pub ok: capi_ArithmeticOverflow,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ArithmeticOverflow {
    pub value: ArithmeticOverflow_Value,
}

pub type ArithmeticOverflow_Value = u32;
impl temporal_rs_ArithmeticOverflow {
    pub const Constrain: ArithmeticOverflow_Value = 0;
    pub const Reject: ArithmeticOverflow_Value = 1;

    #[inline]
    pub unsafe fn new() -> Self { Self { value: Self::Constrain } }

    /// Implicit conversions between enum and ::Value
    #[inline]
    pub unsafe fn new_Value(v: ArithmeticOverflow_Value) -> Self { Self { value: v } }

    #[inline]
    pub unsafe fn to_Value(self) -> ArithmeticOverflow_Value { self.value }

    #[inline]
    pub unsafe fn AsFFI(self) -> capi_ArithmeticOverflow { self.value }
}
