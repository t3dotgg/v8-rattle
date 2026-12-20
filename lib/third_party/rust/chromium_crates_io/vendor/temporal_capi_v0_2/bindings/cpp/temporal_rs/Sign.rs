// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Sign.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Sign.hpp

use crate::imports::abort;

pub type capi_Sign = i32;
pub const Sign_Positive: capi_Sign = 1;
pub const Sign_Zero: capi_Sign = 0;
pub const Sign_Negative: capi_Sign = -1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Sign {
    pub value: Sign_Value,
}

pub type Sign_Value = i32;
impl temporal_rs_Sign {
    pub const Positive: Sign_Value = 1;
    pub const Zero: Sign_Value = 0;
    pub const Negative: Sign_Value = -1;

    /// Implicit conversions between enum and ::Value
    #[inline]
    pub unsafe fn new(v: Sign_Value) -> Self { Self { value: v } }

    #[inline]
    pub unsafe fn to_Value(self) -> Sign_Value { self.value }

    #[inline]
    pub unsafe fn FromFFI(c_enum: capi_Sign) -> Self {
        match c_enum {
            Sign_Positive | Sign_Zero | Sign_Negative => Self::new(c_enum),
            _ => abort(),
        }
    }
}
