// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialTime.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialTime.hpp

use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{OptionU16,
OptionU8};
use crate::src::copies::lib::__optional::optional::{optional_u16, optional_u8};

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
    pub hour: optional_u8,
    pub minute: optional_u8,
    pub second: optional_u8,
    pub millisecond: optional_u16,
    pub microsecond: optional_u16,
    pub nanosecond: optional_u16,
}

impl temporal_rs_PartialTime {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            hour: optional_u8::new(),
            minute: optional_u8::new(),
            second: optional_u8::new(),
            millisecond: optional_u16::new(),
            microsecond: optional_u16::new(),
            nanosecond: optional_u16::new(),
        }
    }

    #[inline]
    pub unsafe fn AsFFI(this: *const Self) -> capi_PartialTime {
        capi_PartialTime {
            hour: if (*this).hour.base.base.base.base.base.has_value() {
                OptionU8 { ok: *optional_u8::value_const(&raw const (*this).hour), is_ok: true }
            } else {
                OptionU8 { ok: 0, is_ok: false }
            },
            minute: if (*this).minute.base.base.base.base.base.has_value() {
                OptionU8 { ok: *optional_u8::value_const(&raw const (*this).minute), is_ok: true }
            } else {
                OptionU8 { ok: 0, is_ok: false }
            },
            second: if (*this).second.base.base.base.base.base.has_value() {
                OptionU8 { ok: *optional_u8::value_const(&raw const (*this).second), is_ok: true }
            } else {
                OptionU8 { ok: 0, is_ok: false }
            },
            millisecond: if (*this).millisecond.base.base.base.base.base.has_value() {
                OptionU16 { ok: *optional_u16::value_const(&raw const (*this).millisecond), is_ok: true }
            } else {
                OptionU16 { ok: 0, is_ok: false }
            },
            microsecond: if (*this).microsecond.base.base.base.base.base.has_value() {
                OptionU16 { ok: *optional_u16::value_const(&raw const (*this).microsecond), is_ok: true }
            } else {
                OptionU16 { ok: 0, is_ok: false }
            },
            nanosecond: if (*this).nanosecond.base.base.base.base.base.has_value() {
                OptionU16 { ok: *optional_u16::value_const(&raw const (*this).nanosecond), is_ok: true }
            } else {
                OptionU16 { ok: 0, is_ok: false }
            },
        }
    }
}
