// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialDuration.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialDuration.hpp

use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{OptionF64,
OptionI64};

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
    pub years: __Cr_optional_15d95<isize>,
    pub months: __Cr_optional_15d95<isize>,
    pub weeks: __Cr_optional_15d95<isize>,
    pub days: __Cr_optional_15d95<isize>,
    pub hours: __Cr_optional_15d95<isize>,
    pub minutes: __Cr_optional_15d95<isize>,
    pub seconds: __Cr_optional_15d95<isize>,
    pub milliseconds: __Cr_optional_15d95<isize>,
    pub microseconds: __Cr_optional_15d95<f64>,
    pub nanoseconds: __Cr_optional_15d95<f64>,
}

impl temporal_rs_PartialDuration {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).years = __Cr_optional_15d95::<isize>::__Cr_new_9baca();
        (*this).months = __Cr_optional_15d95::<isize>::__Cr_new_9baca();
        (*this).weeks = __Cr_optional_15d95::<isize>::__Cr_new_9baca();
        (*this).days = __Cr_optional_15d95::<isize>::__Cr_new_9baca();
        (*this).hours = __Cr_optional_15d95::<isize>::__Cr_new_9baca();
        (*this).minutes = __Cr_optional_15d95::<isize>::__Cr_new_9baca();
        (*this).seconds = __Cr_optional_15d95::<isize>::__Cr_new_9baca();
        (*this).milliseconds = __Cr_optional_15d95::<isize>::__Cr_new_9baca();
        (*this).microseconds = __Cr_optional_15d95::<f64>::__Cr_new_b53cd();
        (*this).nanoseconds = __Cr_optional_15d95::<f64>::__Cr_new_b53cd();
    }

    #[inline]
    pub unsafe fn AsFFI(this: *const Self) -> capi_PartialDuration {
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
        capi_PartialDuration {
            years: if (*this).years.base.base.base.base.base.__Cr_has_value_const_bef97() {
                OptionI64 {
                    ok: *__Cr_optional_15d95::<isize>::__Cr_value_const_f94f7(&raw const (*this).years),
                    is_ok: true,
                }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            months: if (*this).months.base.base.base.base.base.__Cr_has_value_const_bef97() {
                OptionI64 {
                    ok: *__Cr_optional_15d95::<isize>::__Cr_value_const_f94f7(&raw const (*this).months),
                    is_ok: true,
                }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            weeks: if (*this).weeks.base.base.base.base.base.__Cr_has_value_const_bef97() {
                OptionI64 {
                    ok: *__Cr_optional_15d95::<isize>::__Cr_value_const_f94f7(&raw const (*this).weeks),
                    is_ok: true,
                }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            days: if (*this).days.base.base.base.base.base.__Cr_has_value_const_bef97() {
                OptionI64 {
                    ok: *__Cr_optional_15d95::<isize>::__Cr_value_const_f94f7(&raw const (*this).days),
                    is_ok: true,
                }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            hours: if (*this).hours.base.base.base.base.base.__Cr_has_value_const_bef97() {
                OptionI64 {
                    ok: *__Cr_optional_15d95::<isize>::__Cr_value_const_f94f7(&raw const (*this).hours),
                    is_ok: true,
                }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            minutes: if (*this).minutes.base.base.base.base.base.__Cr_has_value_const_bef97() {
                OptionI64 {
                    ok: *__Cr_optional_15d95::<isize>::__Cr_value_const_f94f7(&raw const (*this).minutes),
                    is_ok: true,
                }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            seconds: if (*this).seconds.base.base.base.base.base.__Cr_has_value_const_bef97() {
                OptionI64 {
                    ok: *__Cr_optional_15d95::<isize>::__Cr_value_const_f94f7(&raw const (*this).seconds),
                    is_ok: true,
                }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            milliseconds: if (*this).milliseconds.base.base.base.base.base.__Cr_has_value_const_bef97() {
                OptionI64 {
                    ok: *__Cr_optional_15d95::<isize>::__Cr_value_const_f94f7(&raw const (*this).milliseconds),
                    is_ok: true,
                }
            } else {
                OptionI64 { ok: 0, is_ok: false }
            },
            microseconds: if (*this).microseconds.base.base.base.base.base.__Cr_has_value_const_bef97() {
                OptionF64 {
                    ok: *__Cr_optional_15d95::<f64>::__Cr_value_const_f94f7(&raw const (*this).microseconds),
                    is_ok: true,
                }
            } else {
                OptionF64 { ok: 0.0, is_ok: false }
            },
            nanoseconds: if (*this).nanoseconds.base.base.base.base.base.__Cr_has_value_const_bef97() {
                OptionF64 {
                    ok: *__Cr_optional_15d95::<f64>::__Cr_value_const_f94f7(&raw const (*this).nanoseconds),
                    is_ok: true,
                }
            } else {
                OptionF64 { ok: 0.0, is_ok: false }
            },
        }
    }
}
