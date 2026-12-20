// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Precision.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Precision.hpp

use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::OptionU8;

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
    pub precision: __Cr_optional_15d95<u8>,
}

impl temporal_rs_Precision {
    #[inline]
    pub unsafe fn new() -> Self { Self { is_minute: false, precision: __Cr_optional_15d95::<u8>::__Cr_new_7944d() } }

    #[inline]
    pub unsafe fn AsFFI(this: *const Self) -> capi_Precision {
        // .is_minute =
        // .precision =
        capi_Precision {
            is_minute: (*this).is_minute,
            precision: if (*this).precision.base.base.base.base.base.__Cr_has_value_const_bef97() {
                OptionU8 {
                    ok: *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const (*this).precision),
                    is_ok: true,
                }
            } else {
                OptionU8 { ok: 0, is_ok: false }
            },
        }
    }
}
