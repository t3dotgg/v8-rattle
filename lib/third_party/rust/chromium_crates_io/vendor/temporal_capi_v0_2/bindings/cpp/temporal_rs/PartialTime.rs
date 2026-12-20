// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialTime.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialTime.hpp

use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{OptionU16,
OptionU8};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct capi_PartialTime {
    pub hour: OptionU8,
    pub minute: OptionU8,
    pub second: OptionU8,
    pub millisecond: OptionU16,
    pub microsecond: OptionU16,
    pub nanosecond: OptionU16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PartialTime {
    pub hour: __Cr_optional_15d95<u8>,
    pub minute: __Cr_optional_15d95<u8>,
    pub second: __Cr_optional_15d95<u8>,
    pub millisecond: __Cr_optional_15d95<u16>,
    pub microsecond: __Cr_optional_15d95<u16>,
    pub nanosecond: __Cr_optional_15d95<u16>,
}

impl temporal_rs_PartialTime {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            hour: __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
            minute: __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
            second: __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
            millisecond: __Cr_optional_15d95::<u16>::__Cr_new_35b25(),
            microsecond: __Cr_optional_15d95::<u16>::__Cr_new_35b25(),
            nanosecond: __Cr_optional_15d95::<u16>::__Cr_new_35b25(),
        }
    }

    #[inline]
    pub unsafe fn AsFFI(this: *const Self) -> capi_PartialTime {
        // .hour =
        // .minute =
        // .second =
        // .millisecond =
        // .microsecond =
        // .nanosecond =
        capi_PartialTime {
            hour: if (*this).hour.base.base.base.base.base.__Cr_has_value_const_bef97() {
                OptionU8 {
                    ok: *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const (*this).hour),
                    is_ok: true,
                }
            } else {
                OptionU8 { ok: 0, is_ok: false }
            },
            minute: if (*this).minute.base.base.base.base.base.__Cr_has_value_const_bef97() {
                OptionU8 {
                    ok: *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const (*this).minute),
                    is_ok: true,
                }
            } else {
                OptionU8 { ok: 0, is_ok: false }
            },
            second: if (*this).second.base.base.base.base.base.__Cr_has_value_const_bef97() {
                OptionU8 {
                    ok: *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const (*this).second),
                    is_ok: true,
                }
            } else {
                OptionU8 { ok: 0, is_ok: false }
            },
            millisecond: if (*this).millisecond.base.base.base.base.base.__Cr_has_value_const_bef97() {
                OptionU16 {
                    ok: *__Cr_optional_15d95::<u16>::__Cr_value_const_f94f7(&raw const (*this).millisecond),
                    is_ok: true,
                }
            } else {
                OptionU16 { ok: 0, is_ok: false }
            },
            microsecond: if (*this).microsecond.base.base.base.base.base.__Cr_has_value_const_bef97() {
                OptionU16 {
                    ok: *__Cr_optional_15d95::<u16>::__Cr_value_const_f94f7(&raw const (*this).microsecond),
                    is_ok: true,
                }
            } else {
                OptionU16 { ok: 0, is_ok: false }
            },
            nanosecond: if (*this).nanosecond.base.base.base.base.base.__Cr_has_value_const_bef97() {
                OptionU16 {
                    ok: *__Cr_optional_15d95::<u16>::__Cr_value_const_f94f7(&raw const (*this).nanosecond),
                    is_ok: true,
                }
            } else {
                OptionU16 { ok: 0, is_ok: false }
            },
        }
    }
}
