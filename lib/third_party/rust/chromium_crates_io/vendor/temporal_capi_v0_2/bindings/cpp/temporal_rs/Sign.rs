// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Sign.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Sign.hpp

use crate::imports::abort;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub type Sign = i32;
pub const SIGN_POSITIVE: Sign = 1;
pub const SIGN_ZERO: Sign = 0;
pub const SIGN_NEGATIVE: Sign = -1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsSign {
    pub value: SignValue,
}

pub type SignValue = i32;
impl TemporalRsSign {
    pub const POSITIVE: SignValue = 1;
    pub const ZERO: SignValue = 0;
    pub const NEGATIVE: SignValue = -1;

    /// Implicit conversions between enum and ::Value
    #[inline]
    pub unsafe fn new(v: SignValue) -> Self { Self { value: v } }

    #[inline]
    pub unsafe fn to_sign_value(self) -> SignValue { self.value }

    #[inline]
    pub unsafe fn from_ffi(c_enum: Sign) -> Self {
        match c_enum {
            SIGN_POSITIVE | SIGN_ZERO | SIGN_NEGATIVE => Self::new(c_enum),
            _ => abort(),
        }
    }
}
