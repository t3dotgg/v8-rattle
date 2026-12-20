// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/TemporalError.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/TemporalError.hpp

use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_string_view;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ErrorKind::{
    capi_ErrorKind, temporal_rs_ErrorKind,
};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::OptionStringView;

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
        // .kind =
        // .msg =
        Self {
            kind: temporal_rs_ErrorKind::FromFFI(c_struct.kind),
            msg: if c_struct.msg.is_ok {
                optional_string_view::__Cr_new_T_389_124fd(basic_string_view::<i8, char_traits_i8>::new_T(
                    c_struct.msg.ok.data,
                    c_struct.msg.ok.len,
                ))
            } else {
                optional_string_view::__Cr_new_nullopt_t_7c9c5(nullopt)
            },
        }
    }
}
