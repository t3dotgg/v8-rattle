// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ErrorKind.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ErrorKind.hpp

use crate::imports::abort;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub type ErrorKind = u32;
pub const ERROR_KIND_GENERIC: ErrorKind = 0;
pub const ERROR_KIND_TYPE: ErrorKind = 1;
pub const ERROR_KIND_RANGE: ErrorKind = 2;
pub const ERROR_KIND_SYNTAX: ErrorKind = 3;
pub const ERROR_KIND_ASSERT: ErrorKind = 4;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsErrorKind {
    pub value: ErrorKindValue,
}

pub type ErrorKindValue = u32;
impl TemporalRsErrorKind {
    pub const GENERIC: ErrorKindValue = 0;
    pub const TYPE: ErrorKindValue = 1;
    pub const RANGE: ErrorKindValue = 2;
    pub const SYNTAX: ErrorKindValue = 3;
    pub const ASSERT: ErrorKindValue = 4;

    /// Implicit conversions between enum and ::Value
    #[inline]
    pub unsafe fn new(v: ErrorKindValue) -> Self { Self { value: v } }

    #[inline]
    pub unsafe fn to_error_kind_value(self) -> ErrorKindValue { self.value }

    #[inline]
    pub unsafe fn from_ffi(c_enum: ErrorKind) -> Self {
        match c_enum {
            ERROR_KIND_GENERIC | ERROR_KIND_TYPE | ERROR_KIND_RANGE | ERROR_KIND_SYNTAX | ERROR_KIND_ASSERT => {
                Self::new(c_enum)
            }
            _ => abort(),
        }
    }
}
