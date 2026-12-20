// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialDuration.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialDuration.hpp

use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{OptionF64,
OptionI64};
use crate::src::copies::lib::__optional::optional::{optional_f64, optional_isize};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct capi_PartialDuration {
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
pub struct temporal_rs_PartialDuration {
    pub years: optional_isize,
    pub months: optional_isize,
    pub weeks: optional_isize,
    pub days: optional_isize,
    pub hours: optional_isize,
    pub minutes: optional_isize,
    pub seconds: optional_isize,
    pub milliseconds: optional_isize,
    pub microseconds: optional_f64,
    pub nanoseconds: optional_f64,
}

impl temporal_rs_PartialDuration {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).years = optional_isize::new();
        (*this).months = optional_isize::new();
        (*this).weeks = optional_isize::new();
        (*this).days = optional_isize::new();
        (*this).hours = optional_isize::new();
        (*this).minutes = optional_isize::new();
        (*this).seconds = optional_isize::new();
        (*this).milliseconds = optional_isize::new();
        (*this).microseconds = optional_f64::new();
        (*this).nanoseconds = optional_f64::new();
    }

    #[inline]
    pub unsafe fn AsFFI(this: *const Self) -> capi_PartialDuration {
        capi_PartialDuration {
            years: if (*this).years.base.base.base.base.base.has_value() {
                OptionI64 { ok: *optional_isize::value_const(&raw const (*this).years), is_ok: true }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            months: if (*this).months.base.base.base.base.base.has_value() {
                OptionI64 { ok: *optional_isize::value_const(&raw const (*this).months), is_ok: true }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            weeks: if (*this).weeks.base.base.base.base.base.has_value() {
                OptionI64 { ok: *optional_isize::value_const(&raw const (*this).weeks), is_ok: true }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            days: if (*this).days.base.base.base.base.base.has_value() {
                OptionI64 { ok: *optional_isize::value_const(&raw const (*this).days), is_ok: true }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            hours: if (*this).hours.base.base.base.base.base.has_value() {
                OptionI64 { ok: *optional_isize::value_const(&raw const (*this).hours), is_ok: true }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            minutes: if (*this).minutes.base.base.base.base.base.has_value() {
                OptionI64 { ok: *optional_isize::value_const(&raw const (*this).minutes), is_ok: true }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            seconds: if (*this).seconds.base.base.base.base.base.has_value() {
                OptionI64 { ok: *optional_isize::value_const(&raw const (*this).seconds), is_ok: true }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            milliseconds: if (*this).milliseconds.base.base.base.base.base.has_value() {
                OptionI64 { ok: *optional_isize::value_const(&raw const (*this).milliseconds), is_ok: true }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            microseconds: if (*this).microseconds.base.base.base.base.base.has_value() {
                OptionF64 { ok: *optional_f64::value_const(&raw const (*this).microseconds), is_ok: true }
            } else {
                OptionF64 { ok: 0.0, is_ok: false }
            },
            nanoseconds: if (*this).nanoseconds.base.base.base.base.base.has_value() {
                OptionF64 { ok: *optional_f64::value_const(&raw const (*this).nanoseconds), is_ok: true }
            } else {
                OptionF64 { ok: 0.0, is_ok: false }
            },
        }
    }
}
