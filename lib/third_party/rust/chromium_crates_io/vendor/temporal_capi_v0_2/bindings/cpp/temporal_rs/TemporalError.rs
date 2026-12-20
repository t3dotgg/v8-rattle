// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/TemporalError.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/TemporalError.hpp

use crate::lib::optional::{NULLOPT, OptionalStringView};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ErrorKind::{
    ErrorKind, TemporalRsErrorKind,
};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::OptionStringView;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CapiTemporalError {
    pub kind: ErrorKind,
    pub msg: OptionStringView,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalError {
    pub kind: TemporalRsErrorKind,
    pub msg: OptionalStringView,
}

impl TemporalError {
    #[inline]
    pub unsafe fn from_ffi(c_struct: CapiTemporalError) -> Self {
        // .kind =
        // .msg =
        Self {
            kind: TemporalRsErrorKind::from_ffi(c_struct.kind),
            msg: if c_struct.msg.is_ok {
                OptionalStringView::from_v(basic_string_view::<i8, CharTraitsI8>::with_s(
                    c_struct.msg.ok.data,
                    c_struct.msg.ok.len,
                ))
            } else {
                OptionalStringView::from_nullopt_t(NULLOPT)
            },
        }
    }
}
