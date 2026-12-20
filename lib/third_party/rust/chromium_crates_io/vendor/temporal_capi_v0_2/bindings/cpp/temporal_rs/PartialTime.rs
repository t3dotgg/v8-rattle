// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialTime.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialTime.hpp

use crate::experimental::redline::fast::scope::New;
use crate::lib::optional::optional;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{OptionU16,
OptionU8};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CapiPartialTime {
    pub hour: OptionU8,
    pub minute: OptionU8,
    pub second: OptionU8,
    pub millisecond: OptionU16,
    pub microsecond: OptionU16,
    pub nanosecond: OptionU16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PartialTime {
    pub hour: optional<u8>,
    pub minute: optional<u8>,
    pub second: optional<u8>,
    pub millisecond: optional<u16>,
    pub microsecond: optional<u16>,
    pub nanosecond: optional<u16>,
}

impl PartialTime {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            hour: optional::<u8>::new_2(),
            minute: optional::<u8>::new_2(),
            second: optional::<u8>::new_2(),
            millisecond: optional::<u16>::new_2(),
            microsecond: optional::<u16>::new_2(),
            nanosecond: optional::<u16>::new_2(),
        }
    }
}

impl New for PartialTime {
    #[inline(always)]
    unsafe fn new() -> Self { PartialTime::new() }
}

impl PartialTime {
    #[inline]
    pub unsafe fn as_ffi(this: *const Self) -> CapiPartialTime {
        // .hour =
        // .minute =
        // .second =
        // .millisecond =
        // .microsecond =
        // .nanosecond =
        CapiPartialTime {
            hour: if (*this).hour.base.base.base.base.base.has_value() {
                OptionU8 { ok: *optional::<u8>::value(&raw const (*this).hour), is_ok: true }
            } else {
                OptionU8 { ok: 0, is_ok: false }
            },
            minute: if (*this).minute.base.base.base.base.base.has_value() {
                OptionU8 { ok: *optional::<u8>::value(&raw const (*this).minute), is_ok: true }
            } else {
                OptionU8 { ok: 0, is_ok: false }
            },
            second: if (*this).second.base.base.base.base.base.has_value() {
                OptionU8 { ok: *optional::<u8>::value(&raw const (*this).second), is_ok: true }
            } else {
                OptionU8 { ok: 0, is_ok: false }
            },
            millisecond: if (*this).millisecond.base.base.base.base.base.has_value() {
                OptionU16 { ok: *optional::<u16>::value(&raw const (*this).millisecond), is_ok: true }
            } else {
                OptionU16 { ok: 0, is_ok: false }
            },
            microsecond: if (*this).microsecond.base.base.base.base.base.has_value() {
                OptionU16 { ok: *optional::<u16>::value(&raw const (*this).microsecond), is_ok: true }
            } else {
                OptionU16 { ok: 0, is_ok: false }
            },
            nanosecond: if (*this).nanosecond.base.base.base.base.base.has_value() {
                OptionU16 { ok: *optional::<u16>::value(&raw const (*this).nanosecond), is_ok: true }
            } else {
                OptionU16 { ok: 0, is_ok: false }
            },
        }
    }
}
