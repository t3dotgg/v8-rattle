// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ErrorKind.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ErrorKind.hpp

use crate::imports::abort;

pub type capi_ErrorKind = u32;
pub const ErrorKind_Generic: capi_ErrorKind = 0;
pub const ErrorKind_Type: capi_ErrorKind = 1;
pub const ErrorKind_Range: capi_ErrorKind = 2;
pub const ErrorKind_Syntax: capi_ErrorKind = 3;
pub const ErrorKind_Assert: capi_ErrorKind = 4;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ErrorKind {
    pub value: ErrorKind_Value,
}

pub type ErrorKind_Value = u32;
impl temporal_rs_ErrorKind {
    pub const Generic: ErrorKind_Value = 0;
    pub const Type: ErrorKind_Value = 1;
    pub const Range: ErrorKind_Value = 2;
    pub const Syntax: ErrorKind_Value = 3;
    pub const Assert: ErrorKind_Value = 4;

    /// Implicit conversions between enum and ::Value
    #[inline]
    pub unsafe fn new(v: ErrorKind_Value) -> Self { Self { value: v } }

    #[inline]
    pub unsafe fn to_Value(self) -> ErrorKind_Value { self.value }

    #[inline]
    pub unsafe fn FromFFI(c_enum: capi_ErrorKind) -> Self {
        match c_enum {
            ErrorKind_Generic | ErrorKind_Type | ErrorKind_Range | ErrorKind_Syntax | ErrorKind_Assert => {
                Self::new(c_enum)
            }
            _ => abort(),
        }
    }
}
