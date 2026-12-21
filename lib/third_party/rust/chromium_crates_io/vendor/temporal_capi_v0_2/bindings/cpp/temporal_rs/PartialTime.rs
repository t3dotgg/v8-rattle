// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialTime.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialTime.hpp

use crate::include::v8_maybe::New;
use crate::lib::optional::optional_2;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{OptionU16,
OptionU8};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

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
    pub hour: optional_2<u8>,
    pub minute: optional_2<u8>,
    pub second: optional_2<u8>,
    pub millisecond: optional_2<u16>,
    pub microsecond: optional_2<u16>,
    pub nanosecond: optional_2<u16>,
}

impl PartialTime {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            hour: optional_2::new(),
            minute: optional_2::new(),
            second: optional_2::new(),
            millisecond: optional_2::new(),
            microsecond: optional_2::new(),
            nanosecond: optional_2::new(),
        }
    }
}

rt::forward!(PartialTime as New: new() -> Self = Self::new);

impl PartialTime {
    #[inline]
    pub unsafe fn as_ffi(&self) -> CapiPartialTime {
        // .hour =
        // .minute =
        // .second =
        // .millisecond =
        // .microsecond =
        // .nanosecond =
        CapiPartialTime {
            hour: if self.hour.has_value() {
                OptionU8 { ok: *self.hour.value(), is_ok: true }
            } else {
                OptionU8 { ok: 0, is_ok: false }
            },
            minute: if self.minute.has_value() {
                OptionU8 { ok: *self.minute.value(), is_ok: true }
            } else {
                OptionU8 { ok: 0, is_ok: false }
            },
            second: if self.second.has_value() {
                OptionU8 { ok: *self.second.value(), is_ok: true }
            } else {
                OptionU8 { ok: 0, is_ok: false }
            },
            millisecond: if self.millisecond.has_value() {
                OptionU16 { ok: *self.millisecond.value(), is_ok: true }
            } else {
                OptionU16 { ok: 0, is_ok: false }
            },
            microsecond: if self.microsecond.has_value() {
                OptionU16 { ok: *self.microsecond.value(), is_ok: true }
            } else {
                OptionU16 { ok: 0, is_ok: false }
            },
            nanosecond: if self.nanosecond.has_value() {
                OptionU16 { ok: *self.nanosecond.value(), is_ok: true }
            } else {
                OptionU16 { ok: 0, is_ok: false }
            },
        }
    }
}
