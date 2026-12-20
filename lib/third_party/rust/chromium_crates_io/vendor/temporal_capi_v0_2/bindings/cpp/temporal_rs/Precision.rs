// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Precision.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Precision.hpp

use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::OptionU8;
use crate::src::copies::lib::__optional::optional::optional_u8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct capi_Precision {
    pub is_minute: bool,
    pub precision: OptionU8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Precision {
    pub is_minute: bool,
    pub precision: optional_u8,
}

impl temporal_rs_Precision {
    #[inline]
    pub unsafe fn new() -> Self { Self { is_minute: false, precision: optional_u8::new() } }

    #[inline]
    pub unsafe fn AsFFI(this: *const Self) -> capi_Precision {
        capi_Precision {
            is_minute: (*this).is_minute,
            precision: if (*this).precision.base.base.base.base.base.has_value() {
                OptionU8 { ok: *optional_u8::value_const(&raw const (*this).precision), is_ok: true }
            } else {
                OptionU8 { ok: 0, is_ok: false }
            },
        }
    }
}
