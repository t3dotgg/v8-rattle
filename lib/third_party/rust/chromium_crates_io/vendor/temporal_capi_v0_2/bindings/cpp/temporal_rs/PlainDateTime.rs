// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PlainDateTime.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PlainDateTime.hpp

use crate::imports::{
    temporal_rs_PlainDateTime_add, temporal_rs_PlainDateTime_calendar, temporal_rs_PlainDateTime_clone,
    temporal_rs_PlainDateTime_compare, temporal_rs_PlainDateTime_day, temporal_rs_PlainDateTime_day_of_week,
    temporal_rs_PlainDateTime_day_of_year, temporal_rs_PlainDateTime_days_in_month,
    temporal_rs_PlainDateTime_days_in_week, temporal_rs_PlainDateTime_days_in_year, temporal_rs_PlainDateTime_destroy,
    temporal_rs_PlainDateTime_epoch_ms_for_utc, temporal_rs_PlainDateTime_equals, temporal_rs_PlainDateTime_era,
    temporal_rs_PlainDateTime_era_year, temporal_rs_PlainDateTime_from_parsed, temporal_rs_PlainDateTime_from_partial,
    temporal_rs_PlainDateTime_hour, temporal_rs_PlainDateTime_in_leap_year, temporal_rs_PlainDateTime_microsecond,
    temporal_rs_PlainDateTime_millisecond, temporal_rs_PlainDateTime_minute, temporal_rs_PlainDateTime_month,
    temporal_rs_PlainDateTime_month_code, temporal_rs_PlainDateTime_months_in_year,
    temporal_rs_PlainDateTime_nanosecond, temporal_rs_PlainDateTime_round, temporal_rs_PlainDateTime_second,
    temporal_rs_PlainDateTime_since, temporal_rs_PlainDateTime_subtract, temporal_rs_PlainDateTime_to_ixdtf_string,
    temporal_rs_PlainDateTime_to_plain_date, temporal_rs_PlainDateTime_to_plain_time,
    temporal_rs_PlainDateTime_to_zoned_date_time_with_provider, temporal_rs_PlainDateTime_try_new,
    temporal_rs_PlainDateTime_until, temporal_rs_PlainDateTime_week_of_year, temporal_rs_PlainDateTime_with,
    temporal_rs_PlainDateTime_with_calendar, temporal_rs_PlainDateTime_with_time, temporal_rs_PlainDateTime_year,
    temporal_rs_PlainDateTime_year_of_week,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_i32;
use crate::lib::string::string;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::AnyCalendarKind::temporal_rs_AnyCalendarKind;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ArithmeticOverflow::ArithmeticOverflow_option;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Calendar::Calendar;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DifferenceSettings::temporal_rs_DifferenceSettings;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Disambiguation::temporal_rs_Disambiguation;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayCalendar::temporal_rs_DisplayCalendar;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedDateTime::ParsedDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDateTime::temporal_rs_PartialDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainTime::PlainTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingOptions::temporal_rs_RoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{capi_TemporalError,
temporal_rs_TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::temporal_rs_TimeZone;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ToStringRoundingOptions::temporal_rs_ToStringRoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{Err__TemporalError,
    Ok__isize, Ok__string, Ok__unique_ptr_Duration, Ok__unique_ptr_PlainDateTime, Ok__unique_ptr_ZonedDateTime, WriteFromString,
result_a930, result_c981, result_c9b7, result_isize_TemporalError, result_string_TemporalError};
use crate::opaque::ZonedDateTime;
use crate::src::copies::lib::__memory::unique_ptr::{
    unique_ptr_Duration, unique_ptr_PlainDate, unique_ptr_PlainDateTime, unique_ptr_PlainTime, unique_ptr_ZonedDateTime,
};
use crate::src::copies::lib::__optional::optional::{optional_ArithmeticOverflow, optional_u8};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainDateTime {
    pub _empty: u8,
}

impl PlainDateTime {
    pub unsafe fn add_plain(p0: *mut result_a930, p1: *const Self, p2: *const Duration, p3: usize) {
        Self::add(p0, p1, p2, rt::same_bytes(p3))
    }

    pub unsafe fn subtract_plain(p0: *mut result_a930, p1: *const Self, p2: *const Duration, p3: usize) {
        Self::subtract(p0, p1, p2, rt::same_bytes(p3))
    }

    pub unsafe fn to_ixdtf_string_plain(
        p0: *mut result_string_TemporalError,
        p1: *const Self,
        p2: temporal_rs_ToStringRoundingOptions,
        p3: u32,
    ) {
        Self::to_ixdtf_string(p0, p1, p2, rt::same_bytes(p3))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDateTime_try_new_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainDateTime_try_new_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::PlainDateTime {
        &raw const *self as *mut *mut crate::opaque::PlainDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDateTime_from_partial_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainDateTime_from_partial_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::PlainDateTime {
        &raw const *self as *mut *mut crate::opaque::PlainDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDateTime_from_parsed_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainDateTime_from_parsed_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::PlainDateTime {
        &raw const *self as *mut *mut crate::opaque::PlainDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDateTime_with_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainDateTime_with_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::PlainDateTime {
        &raw const *self as *mut *mut crate::opaque::PlainDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDateTime_with_time_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainDateTime_with_time_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::PlainDateTime {
        &raw const *self as *mut *mut crate::opaque::PlainDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDateTime_week_of_year_result {
    pub ok: u8,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDateTime_year_of_week_result {
    pub ok: i32,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDateTime_era_year_result {
    pub ok: i32,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDateTime_add_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainDateTime_add_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::PlainDateTime {
        &raw const *self as *mut *mut crate::opaque::PlainDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDateTime_subtract_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainDateTime_subtract_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::PlainDateTime {
        &raw const *self as *mut *mut crate::opaque::PlainDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDateTime_until_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainDateTime_until_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Duration {
        &raw const *self as *mut *mut crate::opaque::Duration
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDateTime_since_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainDateTime_since_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Duration {
        &raw const *self as *mut *mut crate::opaque::Duration
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDateTime_round_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainDateTime_round_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::PlainDateTime {
        &raw const *self as *mut *mut crate::opaque::PlainDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDateTime_to_zoned_date_time_with_provider_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainDateTime_to_zoned_date_time_with_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut ZonedDateTime { &raw const *self as *mut *mut ZonedDateTime }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDateTime_epoch_ms_for_utc_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainDateTime_epoch_ms_for_utc_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut isize { &raw const *self as *mut isize }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDateTime_to_ixdtf_string_result {
    pub err: capi_TemporalError,
    pub is_ok: bool,
}

impl PlainDateTime {
    #[inline]
    pub unsafe fn try_new(
        ret: *mut result_a930,
        year: i32,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
        millisecond: u16,
        microsecond: u16,
        nanosecond: u16,
        calendar: temporal_rs_AnyCalendarKind,
    ) {
        let mut result = temporal_rs_PlainDateTime_try_new(
            year,
            month,
            day,
            hour,
            minute,
            second,
            millisecond,
            microsecond,
            nanosecond,
            calendar.AsFFI(),
        );
        *ret = {
            if result.is_ok {
                result_a930::new_Ok__unique_ptr_PlainDateTime_ref(
                    &mut rt::scoped(Ok__unique_ptr_PlainDateTime::new(
                        &mut rt::scoped(
                            unique_ptr_PlainDateTime::new_default_delete_PlainDateTime_0_PlainDateTime_ptr(
                                Self::FromFFI(*result.ok()),
                            ),
                        )
                        .0,
                    ))
                    .0,
                )
            } else {
                result_a930::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn from_partial(
        ret: *mut result_a930,
        partial: temporal_rs_PartialDateTime,
        mut overflow: optional_ArithmeticOverflow,
    ) {
        let mut result = temporal_rs_PlainDateTime_from_partial(
            temporal_rs_PartialDateTime::AsFFI(&raw const partial),
            rt::same_bytes::<ArithmeticOverflow_option, usize>(if overflow.base.base.base.base.base.has_value() {
                ArithmeticOverflow_option {
                    ok: (*optional_ArithmeticOverflow::value(&raw mut overflow)).AsFFI(),
                    is_ok: true,
                }
            } else {
                ArithmeticOverflow_option { ok: 0, is_ok: false }
            }),
        );
        *ret = {
            if result.is_ok {
                result_a930::new_Ok__unique_ptr_PlainDateTime_ref(
                    &mut rt::scoped(Ok__unique_ptr_PlainDateTime::new(
                        &mut rt::scoped(
                            unique_ptr_PlainDateTime::new_default_delete_PlainDateTime_0_PlainDateTime_ptr(
                                Self::FromFFI(*result.ok()),
                            ),
                        )
                        .0,
                    ))
                    .0,
                )
            } else {
                result_a930::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn from_parsed(ret: *mut result_a930, parsed: *const ParsedDateTime) {
        let mut result = temporal_rs_PlainDateTime_from_parsed(ParsedDateTime::AsFFI(parsed));
        *ret = {
            if result.is_ok {
                result_a930::new_Ok__unique_ptr_PlainDateTime_ref(
                    &mut rt::scoped(Ok__unique_ptr_PlainDateTime::new(
                        &mut rt::scoped(
                            unique_ptr_PlainDateTime::new_default_delete_PlainDateTime_0_PlainDateTime_ptr(
                                Self::FromFFI(*result.ok()),
                            ),
                        )
                        .0,
                    ))
                    .0,
                )
            } else {
                result_a930::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn with(
        ret: *mut result_a930,
        this: *const Self,
        partial: temporal_rs_PartialDateTime,
        mut overflow: optional_ArithmeticOverflow,
    ) {
        let mut result = temporal_rs_PlainDateTime_with(
            Self::AsFFI(this),
            temporal_rs_PartialDateTime::AsFFI(&raw const partial),
            rt::same_bytes::<ArithmeticOverflow_option, usize>(if overflow.base.base.base.base.base.has_value() {
                ArithmeticOverflow_option {
                    ok: (*optional_ArithmeticOverflow::value(&raw mut overflow)).AsFFI(),
                    is_ok: true,
                }
            } else {
                ArithmeticOverflow_option { ok: 0, is_ok: false }
            }),
        );
        *ret = {
            if result.is_ok {
                result_a930::new_Ok__unique_ptr_PlainDateTime_ref(
                    &mut rt::scoped(Ok__unique_ptr_PlainDateTime::new(
                        &mut rt::scoped(
                            unique_ptr_PlainDateTime::new_default_delete_PlainDateTime_0_PlainDateTime_ptr(
                                Self::FromFFI(*result.ok()),
                            ),
                        )
                        .0,
                    ))
                    .0,
                )
            } else {
                result_a930::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn with_time(ret: *mut result_a930, this: *const Self, time: *const PlainTime) {
        let mut result = temporal_rs_PlainDateTime_with_time(
            Self::AsFFI(this),
            if !time.is_null() { PlainTime::AsFFI(time) } else { std::ptr::null::<crate::opaque::PlainTime>() },
        );
        *ret = {
            if result.is_ok {
                result_a930::new_Ok__unique_ptr_PlainDateTime_ref(
                    &mut rt::scoped(Ok__unique_ptr_PlainDateTime::new(
                        &mut rt::scoped(
                            unique_ptr_PlainDateTime::new_default_delete_PlainDateTime_0_PlainDateTime_ptr(
                                Self::FromFFI(*result.ok()),
                            ),
                        )
                        .0,
                    ))
                    .0,
                )
            } else {
                result_a930::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn with_calendar(this: *const Self, calendar: temporal_rs_AnyCalendarKind) -> unique_ptr_PlainDateTime {
        let result = temporal_rs_PlainDateTime_with_calendar(Self::AsFFI(this), calendar.AsFFI());
        unique_ptr_PlainDateTime::new_default_delete_PlainDateTime_0_PlainDateTime_ptr(Self::FromFFI(result))
    }

    #[inline]
    pub unsafe fn hour(this: *const Self) -> u8 {
        let result = temporal_rs_PlainDateTime_hour(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn minute(this: *const Self) -> u8 {
        let result = temporal_rs_PlainDateTime_minute(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn second(this: *const Self) -> u8 {
        let result = temporal_rs_PlainDateTime_second(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn millisecond(this: *const Self) -> u16 {
        let result = temporal_rs_PlainDateTime_millisecond(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn microsecond(this: *const Self) -> u16 {
        let result = temporal_rs_PlainDateTime_microsecond(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn nanosecond(this: *const Self) -> u16 {
        let result = temporal_rs_PlainDateTime_nanosecond(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn calendar(this: *const Self) -> *const Calendar {
        let result = temporal_rs_PlainDateTime_calendar(Self::AsFFI(this));
        Calendar::FromFFI(result)
    }

    #[inline]
    pub unsafe fn year(this: *const Self) -> i32 {
        let result = temporal_rs_PlainDateTime_year(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn month(this: *const Self) -> u8 {
        let result = temporal_rs_PlainDateTime_month(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn month_code(ret: *mut string, this: *const Self) {
        string::ctor(ret);
        let _output = rt::guard(ret);
        let mut write = WriteFromString(ret);
        temporal_rs_PlainDateTime_month_code(Self::AsFFI(this), &raw mut write);
        _output.forget();
    }

    #[inline]
    pub unsafe fn day(this: *const Self) -> u8 {
        let result = temporal_rs_PlainDateTime_day(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn day_of_week(this: *const Self) -> u16 {
        let result = temporal_rs_PlainDateTime_day_of_week(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn day_of_year(this: *const Self) -> u16 {
        let result = temporal_rs_PlainDateTime_day_of_year(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn week_of_year(this: *const Self) -> optional_u8 {
        let result: temporal_rs_PlainDateTime_week_of_year_result =
            rt::same_bytes(temporal_rs_PlainDateTime_week_of_year(Self::AsFFI(this)));
        if result.is_ok {
            optional_u8::__Cr_new_u8_ref_0_u8_ref_389_f5e4b(result.ok)
        } else {
            optional_u8::new_nullopt_t(nullopt)
        }
    }

    #[inline]
    pub unsafe fn year_of_week(this: *const Self) -> optional_i32 {
        let result: temporal_rs_PlainDateTime_year_of_week_result =
            rt::same_bytes(temporal_rs_PlainDateTime_year_of_week(Self::AsFFI(this)));
        if result.is_ok {
            optional_i32::__Cr_new_i32_ref_0_i32_ref_389_b1f9e(result.ok)
        } else {
            optional_i32::__Cr_new_nullopt_t_c84d6(nullopt)
        }
    }

    #[inline]
    pub unsafe fn days_in_week(this: *const Self) -> u16 {
        let result = temporal_rs_PlainDateTime_days_in_week(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn days_in_month(this: *const Self) -> u16 {
        let result = temporal_rs_PlainDateTime_days_in_month(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn days_in_year(this: *const Self) -> u16 {
        let result = temporal_rs_PlainDateTime_days_in_year(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn months_in_year(this: *const Self) -> u16 {
        let result = temporal_rs_PlainDateTime_months_in_year(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn in_leap_year(this: *const Self) -> bool {
        let result = temporal_rs_PlainDateTime_in_leap_year(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn era(ret: *mut string, this: *const Self) {
        string::ctor(ret);
        let _output = rt::guard(ret);
        let mut write = WriteFromString(ret);
        temporal_rs_PlainDateTime_era(Self::AsFFI(this), &raw mut write);
        _output.forget();
    }

    #[inline]
    pub unsafe fn era_year(this: *const Self) -> optional_i32 {
        let result: temporal_rs_PlainDateTime_era_year_result =
            rt::same_bytes(temporal_rs_PlainDateTime_era_year(Self::AsFFI(this)));
        if result.is_ok {
            optional_i32::__Cr_new_i32_ref_0_i32_ref_389_b1f9e(result.ok)
        } else {
            optional_i32::__Cr_new_nullopt_t_c84d6(nullopt)
        }
    }

    #[inline]
    pub unsafe fn add(
        ret: *mut result_a930,
        this: *const Self,
        duration: *const Duration,
        mut overflow: optional_ArithmeticOverflow,
    ) {
        let mut result = temporal_rs_PlainDateTime_add(
            Self::AsFFI(this),
            Duration::AsFFI(duration),
            rt::same_bytes::<ArithmeticOverflow_option, usize>(if overflow.base.base.base.base.base.has_value() {
                ArithmeticOverflow_option {
                    ok: (*optional_ArithmeticOverflow::value(&raw mut overflow)).AsFFI(),
                    is_ok: true,
                }
            } else {
                ArithmeticOverflow_option { ok: 0, is_ok: false }
            }),
        );
        *ret = {
            if result.is_ok {
                result_a930::new_Ok__unique_ptr_PlainDateTime_ref(
                    &mut rt::scoped(Ok__unique_ptr_PlainDateTime::new(
                        &mut rt::scoped(
                            unique_ptr_PlainDateTime::new_default_delete_PlainDateTime_0_PlainDateTime_ptr(
                                Self::FromFFI(*result.ok()),
                            ),
                        )
                        .0,
                    ))
                    .0,
                )
            } else {
                result_a930::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn subtract(
        ret: *mut result_a930,
        this: *const Self,
        duration: *const Duration,
        mut overflow: optional_ArithmeticOverflow,
    ) {
        let mut result = temporal_rs_PlainDateTime_subtract(
            Self::AsFFI(this),
            Duration::AsFFI(duration),
            rt::same_bytes::<ArithmeticOverflow_option, usize>(if overflow.base.base.base.base.base.has_value() {
                ArithmeticOverflow_option {
                    ok: (*optional_ArithmeticOverflow::value(&raw mut overflow)).AsFFI(),
                    is_ok: true,
                }
            } else {
                ArithmeticOverflow_option { ok: 0, is_ok: false }
            }),
        );
        *ret = {
            if result.is_ok {
                result_a930::new_Ok__unique_ptr_PlainDateTime_ref(
                    &mut rt::scoped(Ok__unique_ptr_PlainDateTime::new(
                        &mut rt::scoped(
                            unique_ptr_PlainDateTime::new_default_delete_PlainDateTime_0_PlainDateTime_ptr(
                                Self::FromFFI(*result.ok()),
                            ),
                        )
                        .0,
                    ))
                    .0,
                )
            } else {
                result_a930::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn until(
        ret: *mut result_c981,
        this: *const Self,
        other: *const Self,
        settings: temporal_rs_DifferenceSettings,
    ) {
        let mut result = temporal_rs_PlainDateTime_until(
            Self::AsFFI(this),
            Self::AsFFI(other),
            temporal_rs_DifferenceSettings::AsFFI(&raw const settings),
        );
        *ret = {
            if result.is_ok {
                result_c981::new_Ok__unique_ptr_Duration_ref(
                    &mut rt::scoped(Ok__unique_ptr_Duration::new(
                        &mut rt::scoped(unique_ptr_Duration::new_default_delete_Duration_0_Duration_ptr(
                            Duration::FromFFI(*result.ok()),
                        ))
                        .0,
                    ))
                    .0,
                )
            } else {
                result_c981::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn since(
        ret: *mut result_c981,
        this: *const Self,
        other: *const Self,
        settings: temporal_rs_DifferenceSettings,
    ) {
        let mut result = temporal_rs_PlainDateTime_since(
            Self::AsFFI(this),
            Self::AsFFI(other),
            temporal_rs_DifferenceSettings::AsFFI(&raw const settings),
        );
        *ret = {
            if result.is_ok {
                result_c981::new_Ok__unique_ptr_Duration_ref(
                    &mut rt::scoped(Ok__unique_ptr_Duration::new(
                        &mut rt::scoped(unique_ptr_Duration::new_default_delete_Duration_0_Duration_ptr(
                            Duration::FromFFI(*result.ok()),
                        ))
                        .0,
                    ))
                    .0,
                )
            } else {
                result_c981::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, other: *const Self) -> bool {
        let result = temporal_rs_PlainDateTime_equals(Self::AsFFI(this), Self::AsFFI(other));
        result
    }

    #[inline]
    pub unsafe fn compare(one: *const Self, two: *const Self) -> i8 {
        let result = temporal_rs_PlainDateTime_compare(Self::AsFFI(one), Self::AsFFI(two));
        result
    }

    #[inline]
    pub unsafe fn round(ret: *mut result_a930, this: *const Self, options: temporal_rs_RoundingOptions) {
        let mut result =
            temporal_rs_PlainDateTime_round(Self::AsFFI(this), temporal_rs_RoundingOptions::AsFFI(&raw const options));
        *ret = {
            if result.is_ok {
                result_a930::new_Ok__unique_ptr_PlainDateTime_ref(
                    &mut rt::scoped(Ok__unique_ptr_PlainDateTime::new(
                        &mut rt::scoped(
                            unique_ptr_PlainDateTime::new_default_delete_PlainDateTime_0_PlainDateTime_ptr(
                                Self::FromFFI(*result.ok()),
                            ),
                        )
                        .0,
                    ))
                    .0,
                )
            } else {
                result_a930::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn to_plain_date(this: *const Self) -> unique_ptr_PlainDate {
        let result = temporal_rs_PlainDateTime_to_plain_date(Self::AsFFI(this));
        unique_ptr_PlainDate::new_default_delete_PlainDate_0_PlainDate_ptr(PlainDate::FromFFI(result))
    }

    #[inline]
    pub unsafe fn to_plain_time(this: *const Self) -> unique_ptr_PlainTime {
        let result = temporal_rs_PlainDateTime_to_plain_time(Self::AsFFI(this));
        unique_ptr_PlainTime::new_default_delete_PlainTime_0_PlainTime_ptr(PlainTime::FromFFI(result))
    }

    #[inline]
    pub unsafe fn to_zoned_date_time_with_provider(
        ret: *mut result_c9b7,
        this: *const Self,
        time_zone: temporal_rs_TimeZone,
        disambiguation: temporal_rs_Disambiguation,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_PlainDateTime_to_zoned_date_time_with_provider(
            Self::AsFFI(this),
            temporal_rs_TimeZone::AsFFI(&raw const time_zone),
            disambiguation.AsFFI(),
            Provider::AsFFI(p),
        );
        *ret = {
            if result.is_ok {
                result_c9b7::new_Ok__unique_ptr_ZonedDateTime_ref(&mut rt::scoped(Ok__unique_ptr_ZonedDateTime::new(&mut rt::scoped(unique_ptr_ZonedDateTime::new_default_delete_ZonedDateTime_0_ZonedDateTime_ptr(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime::FromFFI(*result.ok()))).0)).0)
            } else {
                result_c9b7::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn epoch_ms_for_utc(this: *const Self) -> result_isize_TemporalError {
        let mut result = temporal_rs_PlainDateTime_epoch_ms_for_utc(Self::AsFFI(this));
        if result.is_ok {
            result_isize_TemporalError::new(Ok__isize::new_isize_void(*result.ok()))
        } else {
            result_isize_TemporalError::new_Err__TemporalError_ref(&mut Err__TemporalError::new(
                &mut temporal_rs_TemporalError::FromFFI(*result.err()),
            ))
        }
    }

    #[inline]
    pub unsafe fn to_ixdtf_string(
        ret: *mut result_string_TemporalError,
        this: *const Self,
        options: temporal_rs_ToStringRoundingOptions,
        display_calendar: temporal_rs_DisplayCalendar,
    ) {
        let mut output = rt::room!(string);
        string::ctor(&raw mut output);
        let _output = rt::guard(&raw mut output);
        let mut write = WriteFromString(&raw mut output);
        let result = temporal_rs_PlainDateTime_to_ixdtf_string(
            Self::AsFFI(this),
            temporal_rs_ToStringRoundingOptions::AsFFI(&raw const options),
            display_calendar.AsFFI(),
            &raw mut write,
        );
        {
            rt::temp!(t_1, Ok__string);
            if result.is_ok {
                Ok__string::ctor(t_1.p(), &raw mut output);
                result_string_TemporalError::ctor(ret, t_1.live());
            } else {
                *ret = result_string_TemporalError::new(&mut Err__TemporalError::new(
                    &mut temporal_rs_TemporalError::FromFFI(result.err),
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn clone(this: *const Self) -> unique_ptr_PlainDateTime {
        let result = temporal_rs_PlainDateTime_clone(Self::AsFFI(this));
        unique_ptr_PlainDateTime::new_default_delete_PlainDateTime_0_PlainDateTime_ptr(Self::FromFFI(result))
    }

    #[inline]
    pub unsafe fn AsFFI(this: *const Self) -> *const crate::opaque::PlainDateTime {
        this as *const crate::opaque::PlainDateTime
    }

    #[inline]
    pub unsafe fn FromFFI(ptr: *mut crate::opaque::PlainDateTime) -> *mut Self { ptr as *mut Self }

    #[inline]
    pub unsafe fn op_delete(ptr: *mut rt::c_void) {
        temporal_rs_PlainDateTime_destroy(ptr as *mut crate::opaque::PlainDateTime);
    }
}
