// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/TemporalError.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/TemporalError.hpp

use crate::lib::optional::{NULLOPT, optional};
use crate::lib::string_view::string_view;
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
    pub msg: optional<string_view>,
}

impl TemporalError {
    #[inline]
    pub unsafe fn from_ffi(c_struct: CapiTemporalError) -> Self {
        // .kind =
        // .msg =
        Self {
            kind: TemporalRsErrorKind::from_ffi(c_struct.kind),
            msg: if c_struct.msg.is_ok {
                optional::<string_view>::from_v(string_view::with_s(c_struct.msg.ok.data, c_struct.msg.ok.len))
            } else {
                optional::<string_view>::from_nullopt_t(NULLOPT)
            },
        }
    }
}
