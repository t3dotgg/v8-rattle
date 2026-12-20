// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/TemporalError.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/TemporalError.hpp

use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::string_view::string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ErrorKind::{
    capi_ErrorKind, temporal_rs_ErrorKind,
};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::OptionStringView;
use crate::src::copies::lib::__optional::optional::optional_string_view;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct capi_TemporalError {
    pub kind: capi_ErrorKind,
    pub msg: OptionStringView,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_TemporalError {
    pub kind: temporal_rs_ErrorKind,
    pub msg: optional_string_view,
}

impl temporal_rs_TemporalError {
    #[inline]
    pub unsafe fn FromFFI(c_struct: capi_TemporalError) -> Self {
        Self {
            kind: temporal_rs_ErrorKind::FromFFI(c_struct.kind),
            msg: if c_struct.msg.is_ok {
                optional_string_view::new_string_view_0(string_view::new_i8_ptr_usize(
                    c_struct.msg.ok.data,
                    c_struct.msg.ok.len,
                ))
            } else {
                optional_string_view::new_nullopt_t(nullopt)
            },
        }
    }
}
