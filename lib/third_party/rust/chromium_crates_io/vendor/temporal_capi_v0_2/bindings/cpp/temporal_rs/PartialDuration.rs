// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialDuration.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialDuration.hpp

use crate::experimental::redline::base::json_parser::Construct;
use crate::lib::optional::optional;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{OptionF64,
OptionI64};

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
    pub years: optional<isize>,
    pub months: optional<isize>,
    pub weeks: optional<isize>,
    pub days: optional<isize>,
    pub hours: optional<isize>,
    pub minutes: optional<isize>,
    pub seconds: optional<isize>,
    pub milliseconds: optional<isize>,
    pub microseconds: optional<f64>,
    pub nanoseconds: optional<f64>,
}

impl PartialDuration {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).years = optional::<isize>::new_isize();
        (*this).months = optional::<isize>::new_isize();
        (*this).weeks = optional::<isize>::new_isize();
        (*this).days = optional::<isize>::new_isize();
        (*this).hours = optional::<isize>::new_isize();
        (*this).minutes = optional::<isize>::new_isize();
        (*this).seconds = optional::<isize>::new_isize();
        (*this).milliseconds = optional::<isize>::new_isize();
        (*this).microseconds = optional::<f64>::new_f64();
        (*this).nanoseconds = optional::<f64>::new_f64();
    }
}

impl Construct for PartialDuration {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { PartialDuration::construct(this) }
}

impl PartialDuration {
    #[inline]
    pub unsafe fn as_ffi(this: *const Self) -> CapiPartialDuration {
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
            years: if (*this).years.base.base.base.base.base.has_value() {
                OptionI64 { ok: *optional::<isize>::value(&raw const (*this).years), is_ok: true }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            months: if (*this).months.base.base.base.base.base.has_value() {
                OptionI64 { ok: *optional::<isize>::value(&raw const (*this).months), is_ok: true }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            weeks: if (*this).weeks.base.base.base.base.base.has_value() {
                OptionI64 { ok: *optional::<isize>::value(&raw const (*this).weeks), is_ok: true }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            days: if (*this).days.base.base.base.base.base.has_value() {
                OptionI64 { ok: *optional::<isize>::value(&raw const (*this).days), is_ok: true }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            hours: if (*this).hours.base.base.base.base.base.has_value() {
                OptionI64 { ok: *optional::<isize>::value(&raw const (*this).hours), is_ok: true }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            minutes: if (*this).minutes.base.base.base.base.base.has_value() {
                OptionI64 { ok: *optional::<isize>::value(&raw const (*this).minutes), is_ok: true }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            seconds: if (*this).seconds.base.base.base.base.base.has_value() {
                OptionI64 { ok: *optional::<isize>::value(&raw const (*this).seconds), is_ok: true }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            milliseconds: if (*this).milliseconds.base.base.base.base.base.has_value() {
                OptionI64 { ok: *optional::<isize>::value(&raw const (*this).milliseconds), is_ok: true }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            microseconds: if (*this).microseconds.base.base.base.base.base.has_value() {
                OptionF64 { ok: *optional::<f64>::value(&raw const (*this).microseconds), is_ok: true }
            } else {
                OptionF64 { ok: 0.0, is_ok: false }
            },
            nanoseconds: if (*this).nanoseconds.base.base.base.base.base.has_value() {
                OptionF64 { ok: *optional::<f64>::value(&raw const (*this).nanoseconds), is_ok: true }
            } else {
                OptionF64 { ok: 0.0, is_ok: false }
            },
        }
    }
}
