// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialDuration.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialDuration.hpp

use crate::lib::optional::optional_2;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{OptionF64,
OptionI64};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CapiPartialDuration {
    pub years: OptionI64,
    pub months: OptionI64,
    pub weeks: OptionI64,
    pub days: OptionI64,
    pub hours: OptionI64,
    pub minutes: OptionI64,
    pub seconds: OptionI64,
    pub milliseconds: OptionI64,
    pub microseconds: OptionF64,
    pub nanoseconds: OptionF64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PartialDuration {
    pub years: optional_2<isize>,
    pub months: optional_2<isize>,
    pub weeks: optional_2<isize>,
    pub days: optional_2<isize>,
    pub hours: optional_2<isize>,
    pub minutes: optional_2<isize>,
    pub seconds: optional_2<isize>,
    pub milliseconds: optional_2<isize>,
    pub microseconds: optional_2<f64>,
    pub nanoseconds: optional_2<f64>,
}

impl PartialDuration {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().years = optional_2::<isize>::new();
        self.m().months = optional_2::<isize>::new();
        self.m().weeks = optional_2::<isize>::new();
        self.m().days = optional_2::<isize>::new();
        self.m().hours = optional_2::<isize>::new();
        self.m().minutes = optional_2::<isize>::new();
        self.m().seconds = optional_2::<isize>::new();
        self.m().milliseconds = optional_2::<isize>::new();
        self.m().microseconds = optional_2::<f64>::new();
        self.m().nanoseconds = optional_2::<f64>::new();
    }

    #[inline]
    pub unsafe fn as_ffi(&self) -> CapiPartialDuration {
        // .years =
        // .months =
        // .weeks =
        // .days =
        // .hours =
        // .minutes =
        // .seconds =
        // .milliseconds =
        // .microseconds =
        // .nanoseconds =
        CapiPartialDuration {
            years: if self.years.has_value() {
                OptionI64 { ok: *self.years.value(), is_ok: true }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            months: if self.months.has_value() {
                OptionI64 { ok: *self.months.value(), is_ok: true }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            weeks: if self.weeks.has_value() {
                OptionI64 { ok: *self.weeks.value(), is_ok: true }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            days: if self.days.has_value() {
                OptionI64 { ok: *self.days.value(), is_ok: true }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            hours: if self.hours.has_value() {
                OptionI64 { ok: *self.hours.value(), is_ok: true }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            minutes: if self.minutes.has_value() {
                OptionI64 { ok: *self.minutes.value(), is_ok: true }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            seconds: if self.seconds.has_value() {
                OptionI64 { ok: *self.seconds.value(), is_ok: true }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            milliseconds: if self.milliseconds.has_value() {
                OptionI64 { ok: *self.milliseconds.value(), is_ok: true }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            microseconds: if self.microseconds.has_value() {
                OptionF64 { ok: *self.microseconds.value(), is_ok: true }
            } else {
                OptionF64 { ok: 0.0, is_ok: false }
            },
            nanoseconds: if self.nanoseconds.has_value() {
                OptionF64 { ok: *self.nanoseconds.value(), is_ok: true }
            } else {
                OptionF64 { ok: 0.0, is_ok: false }
            },
        }
    }
}
