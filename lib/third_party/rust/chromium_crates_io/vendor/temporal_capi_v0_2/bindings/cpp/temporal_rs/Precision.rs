// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Precision.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Precision.hpp

use crate::experimental::redline::fast::scope::New;
use crate::lib::optional::optional;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::OptionU8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CapiPrecision {
    pub is_minute: bool,
    pub precision: OptionU8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Precision {
    pub is_minute: bool,
    pub precision: optional<u8>,
}

impl Precision {
    #[inline]
    pub unsafe fn new() -> Self { Self { is_minute: false, precision: optional::<u8>::new_2() } }
}

impl New for Precision {
    #[inline(always)]
    unsafe fn new() -> Self { Precision::new() }
}

impl Precision {
    #[inline]
    pub unsafe fn as_ffi(this: *const Self) -> CapiPrecision {
        // .is_minute =
        // .precision =
        CapiPrecision {
            is_minute: (*this).is_minute,
            precision: if (*this).precision.base.base.base.base.base.has_value() {
                OptionU8 { ok: *optional::<u8>::value(&raw const (*this).precision), is_ok: true }
            } else {
                OptionU8 { ok: 0, is_ok: false }
            },
        }
    }
}
