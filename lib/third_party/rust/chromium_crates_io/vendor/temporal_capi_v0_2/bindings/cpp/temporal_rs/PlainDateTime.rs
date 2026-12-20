// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PlainDateTime.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PlainDateTime.hpp

use crate::opaque;
use crate::imports::{
    temporal_rs_plain_date_time_add, temporal_rs_plain_date_time_calendar, temporal_rs_plain_date_time_clone,
    temporal_rs_plain_date_time_compare, temporal_rs_plain_date_time_day, temporal_rs_plain_date_time_day_of_week,
    temporal_rs_plain_date_time_day_of_year, temporal_rs_plain_date_time_days_in_month,
    temporal_rs_plain_date_time_days_in_week, temporal_rs_plain_date_time_days_in_year,
    temporal_rs_plain_date_time_destroy, temporal_rs_plain_date_time_epoch_ms_for_utc,
    temporal_rs_plain_date_time_equals, temporal_rs_plain_date_time_era, temporal_rs_plain_date_time_era_year,
    temporal_rs_plain_date_time_from_parsed, temporal_rs_plain_date_time_from_partial,
    temporal_rs_plain_date_time_hour, temporal_rs_plain_date_time_in_leap_year,
    temporal_rs_plain_date_time_microsecond, temporal_rs_plain_date_time_millisecond,
    temporal_rs_plain_date_time_minute, temporal_rs_plain_date_time_month, temporal_rs_plain_date_time_month_code,
    temporal_rs_plain_date_time_months_in_year, temporal_rs_plain_date_time_nanosecond,
    temporal_rs_plain_date_time_round, temporal_rs_plain_date_time_second, temporal_rs_plain_date_time_since,
    temporal_rs_plain_date_time_subtract, temporal_rs_plain_date_time_to_ixdtf_string,
    temporal_rs_plain_date_time_to_plain_date, temporal_rs_plain_date_time_to_plain_time,
    temporal_rs_plain_date_time_to_zoned_date_time_with_provider, temporal_rs_plain_date_time_try_new,
    temporal_rs_plain_date_time_until, temporal_rs_plain_date_time_week_of_year, temporal_rs_plain_date_time_with,
    temporal_rs_plain_date_time_with_calendar, temporal_rs_plain_date_time_with_time, temporal_rs_plain_date_time_year,
    temporal_rs_plain_date_time_year_of_week,
};
use crate::lib::memory::{OperatorDelete, default_delete, unique_ptr};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::string::string;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::AnyCalendarKind::AnyCalendarKind;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ArithmeticOverflow::{ArithmeticOverflow,
ArithmeticOverflowOption};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Calendar::Calendar;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DifferenceSettings::DifferenceSettings;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Disambiguation::Disambiguation;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayCalendar::DisplayCalendar;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedDateTime::ParsedDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDateTime::PartialDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainTime::PlainTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingOptions::RoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{CapiTemporalError,
TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::TimeZone;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ToStringRoundingOptions::ToStringRoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{Err,
Ok, ResultDuration, ResultPlainDateTime, ResultZonedDateTime, result, write_from_string};
use crate::lib::variant::{VariantIsize, VariantString};
use crate::opaque::ZonedDateTime;
use crate::src::objects::js_date_time_format;
use crate::src::objects::js_temporal_objects::{
    Day, Hour, Microsecond, Millisecond, Minute, Month, Nanosecond, Second, With, Year,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainDateTime {
    pub _empty: u8,
}

impl PlainDateTime {
    pub unsafe fn add_plain(p0: *mut ResultPlainDateTime, p1: *const Self, p2: *const Duration, p3: usize) {
        Self::add(p0, p1, p2, rt::same_bytes(p3))
    }

    pub unsafe fn subtract_plain(p0: *mut ResultPlainDateTime, p1: *const Self, p2: *const Duration, p3: usize) {
        Self::subtract(p0, p1, p2, rt::same_bytes(p3))
    }

    pub unsafe fn to_ixdtf_string_plain(
        p0: *mut result<string, TemporalError, VariantString>,
        p1: *const Self,
        p2: ToStringRoundingOptions,
        p3: u32,
    ) {
        Self::to_ixdtf_string(p0, p1, p2, rt::same_bytes(p3))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateTimeTryNewResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateTimeTryNewResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainDateTime {
        &raw const self.bytes as *mut *mut opaque::PlainDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateTimeFromPartialResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateTimeFromPartialResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainDateTime {
        &raw const self.bytes as *mut *mut opaque::PlainDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateTimeFromParsedResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateTimeFromParsedResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainDateTime {
        &raw const self.bytes as *mut *mut opaque::PlainDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateTimeWithResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateTimeWithResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainDateTime {
        &raw const self.bytes as *mut *mut opaque::PlainDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateTimeWithTimeResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateTimeWithTimeResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainDateTime {
        &raw const self.bytes as *mut *mut opaque::PlainDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateTimeWeekOfYearResult {
    pub ok: u8,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateTimeYearOfWeekResult {
    pub ok: i32,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateTimeEraYearResult {
    pub ok: i32,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateTimeAddResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateTimeAddResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainDateTime {
        &raw const self.bytes as *mut *mut opaque::PlainDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateTimeSubtractResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateTimeSubtractResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainDateTime {
        &raw const self.bytes as *mut *mut opaque::PlainDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateTimeUntilResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateTimeUntilResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::Duration { &raw const self.bytes as *mut *mut opaque::Duration }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateTimeSinceResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateTimeSinceResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::Duration { &raw const self.bytes as *mut *mut opaque::Duration }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateTimeRoundResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateTimeRoundResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainDateTime {
        &raw const self.bytes as *mut *mut opaque::PlainDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateTimeToZonedDateTimeWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateTimeToZonedDateTimeWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut ZonedDateTime { &raw const self.bytes as *mut *mut ZonedDateTime }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateTimeEpochMsForUtcResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateTimeEpochMsForUtcResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut isize { &raw const self.bytes as *mut isize }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateTimeToIxdtfStringResult {
    pub err: CapiTemporalError,
    pub is_ok: bool,
}

impl PlainDateTime {
    #[inline]
    pub unsafe fn try_new(
        ret: *mut ResultPlainDateTime,
        year: i32,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
        millisecond: u16,
        microsecond: u16,
        nanosecond: u16,
        calendar: AnyCalendarKind,
    ) {
        let mut result = temporal_rs_plain_date_time_try_new(
            year,
            month,
            day,
            hour,
            minute,
            second,
            millisecond,
            microsecond,
            nanosecond,
            calendar.as_ffi(),
        );
        *ret = {
            if result.is_ok {
                ResultPlainDateTime::new(
                    &mut rt::scoped(Ok::<unique_ptr<Self, default_delete<Self>>>::new(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_p(Self::from_ffi(*result.ok())))
                            .0,
                    ))
                    .0,
                )
            } else {
                ResultPlainDateTime::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(
                    *result.err(),
                )))
            }
        };
    }

    #[inline]
    pub unsafe fn from_partial(
        ret: *mut ResultPlainDateTime,
        partial: PartialDateTime,
        mut overflow: optional<ArithmeticOverflow>,
    ) {
        let mut result = temporal_rs_plain_date_time_from_partial(
            PartialDateTime::as_ffi(&raw const partial),
            rt::same_bytes::<ArithmeticOverflowOption, usize>(if overflow.base.base.base.base.base.has_value() {
                ArithmeticOverflowOption {
                    ok: (*optional::<ArithmeticOverflow>::value_mut(&raw mut overflow)).as_ffi(),
                    is_ok: true,
                }
            } else {
                ArithmeticOverflowOption { ok: 0, is_ok: false }
            }),
        );
        *ret = {
            if result.is_ok {
                ResultPlainDateTime::new(
                    &mut rt::scoped(Ok::<unique_ptr<Self, default_delete<Self>>>::new(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_p(Self::from_ffi(*result.ok())))
                            .0,
                    ))
                    .0,
                )
            } else {
                ResultPlainDateTime::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(
                    *result.err(),
                )))
            }
        };
    }

    #[inline]
    pub unsafe fn from_parsed(ret: *mut ResultPlainDateTime, parsed: *const ParsedDateTime) {
        let mut result = temporal_rs_plain_date_time_from_parsed(ParsedDateTime::as_ffi(parsed));
        *ret = {
            if result.is_ok {
                ResultPlainDateTime::new(
                    &mut rt::scoped(Ok::<unique_ptr<Self, default_delete<Self>>>::new(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_p(Self::from_ffi(*result.ok())))
                            .0,
                    ))
                    .0,
                )
            } else {
                ResultPlainDateTime::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(
                    *result.err(),
                )))
            }
        };
    }

    #[inline]
    pub unsafe fn with(
        ret: *mut ResultPlainDateTime,
        this: *const Self,
        partial: PartialDateTime,
        mut overflow: optional<ArithmeticOverflow>,
    ) {
        let mut result = temporal_rs_plain_date_time_with(
            Self::as_ffi(this),
            PartialDateTime::as_ffi(&raw const partial),
            rt::same_bytes::<ArithmeticOverflowOption, usize>(if overflow.base.base.base.base.base.has_value() {
                ArithmeticOverflowOption {
                    ok: (*optional::<ArithmeticOverflow>::value_mut(&raw mut overflow)).as_ffi(),
                    is_ok: true,
                }
            } else {
                ArithmeticOverflowOption { ok: 0, is_ok: false }
            }),
        );
        *ret = {
            if result.is_ok {
                ResultPlainDateTime::new(
                    &mut rt::scoped(Ok::<unique_ptr<Self, default_delete<Self>>>::new(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_p(Self::from_ffi(*result.ok())))
                            .0,
                    ))
                    .0,
                )
            } else {
                ResultPlainDateTime::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(
                    *result.err(),
                )))
            }
        };
    }
}

rt::forward!(PlainDateTime as With<PartialDateTime>: with(ret: *mut ResultPlainDateTime, this: *const Self, partial: PartialDateTime, overflow: optional<ArithmeticOverflow>) = Self::with);

impl PlainDateTime {
    #[inline]
    pub unsafe fn with_time(ret: *mut ResultPlainDateTime, this: *const Self, time: *const PlainTime) {
        let mut result = temporal_rs_plain_date_time_with_time(
            Self::as_ffi(this),
            if !time.is_null() { PlainTime::as_ffi(time) } else { std::ptr::null::<opaque::PlainTime>() },
        );
        *ret = {
            if result.is_ok {
                ResultPlainDateTime::new(
                    &mut rt::scoped(Ok::<unique_ptr<Self, default_delete<Self>>>::new(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_p(Self::from_ffi(*result.ok())))
                            .0,
                    ))
                    .0,
                )
            } else {
                ResultPlainDateTime::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(
                    *result.err(),
                )))
            }
        };
    }

    #[inline]
    pub unsafe fn with_calendar(
        this: *const Self,
        calendar: AnyCalendarKind,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let result = temporal_rs_plain_date_time_with_calendar(Self::as_ffi(this), calendar.as_ffi());
        unique_ptr::with_p(Self::from_ffi(result))
    }

    #[inline]
    pub unsafe fn hour(this: *const Self) -> u8 {
        let result = temporal_rs_plain_date_time_hour(Self::as_ffi(this));
        result
    }
}

rt::forward!(PlainDateTime as Hour: hour(this: *const Self) -> u8 = Self::hour);

impl PlainDateTime {
    #[inline]
    pub unsafe fn minute(this: *const Self) -> u8 {
        let result = temporal_rs_plain_date_time_minute(Self::as_ffi(this));
        result
    }
}

rt::forward!(PlainDateTime as Minute: minute(this: *const Self) -> u8 = Self::minute);

impl PlainDateTime {
    #[inline]
    pub unsafe fn second(this: *const Self) -> u8 {
        let result = temporal_rs_plain_date_time_second(Self::as_ffi(this));
        result
    }
}

rt::forward!(PlainDateTime as Second: second(this: *const Self) -> u8 = Self::second);

impl PlainDateTime {
    #[inline]
    pub unsafe fn millisecond(this: *const Self) -> u16 {
        let result = temporal_rs_plain_date_time_millisecond(Self::as_ffi(this));
        result
    }
}

rt::forward!(PlainDateTime as Millisecond: millisecond(this: *const Self) -> u16 = Self::millisecond);

impl PlainDateTime {
    #[inline]
    pub unsafe fn microsecond(this: *const Self) -> u16 {
        let result = temporal_rs_plain_date_time_microsecond(Self::as_ffi(this));
        result
    }
}

rt::forward!(PlainDateTime as Microsecond: microsecond(this: *const Self) -> u16 = Self::microsecond);

impl PlainDateTime {
    #[inline]
    pub unsafe fn nanosecond(this: *const Self) -> u16 {
        let result = temporal_rs_plain_date_time_nanosecond(Self::as_ffi(this));
        result
    }
}

rt::forward!(PlainDateTime as Nanosecond: nanosecond(this: *const Self) -> u16 = Self::nanosecond);

impl PlainDateTime {
    #[inline]
    pub unsafe fn calendar(this: *const Self) -> *const Calendar {
        let result = temporal_rs_plain_date_time_calendar(Self::as_ffi(this));
        Calendar::from_ffi(result)
    }
}

rt::forward!(PlainDateTime as js_date_time_format::Calendar: calendar(this: *const Self) -> *const Calendar = Self::calendar);

impl PlainDateTime {
    #[inline]
    pub unsafe fn year(this: *const Self) -> i32 {
        let result = temporal_rs_plain_date_time_year(Self::as_ffi(this));
        result
    }
}

rt::forward!(PlainDateTime as Year: year(this: *const Self) -> i32 = Self::year);

impl PlainDateTime {
    #[inline]
    pub unsafe fn month(this: *const Self) -> u8 {
        let result = temporal_rs_plain_date_time_month(Self::as_ffi(this));
        result
    }
}

rt::forward!(PlainDateTime as Month: month(this: *const Self) -> u8 = Self::month);

impl PlainDateTime {
    #[inline]
    pub unsafe fn month_code(ret: *mut string, this: *const Self) {
        *ret = string::new();
        let _output = rt::guard(ret);
        let mut write = write_from_string(ret);
        temporal_rs_plain_date_time_month_code(Self::as_ffi(this), &raw mut write);
        core::mem::forget(_output);
    }

    #[inline]
    pub unsafe fn day(this: *const Self) -> u8 {
        let result = temporal_rs_plain_date_time_day(Self::as_ffi(this));
        result
    }
}

rt::forward!(PlainDateTime as Day: day(this: *const Self) -> u8 = Self::day);

impl PlainDateTime {
    #[inline]
    pub unsafe fn day_of_week(this: *const Self) -> u16 {
        let result = temporal_rs_plain_date_time_day_of_week(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn day_of_year(this: *const Self) -> u16 {
        let result = temporal_rs_plain_date_time_day_of_year(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn week_of_year(this: *const Self) -> optional<u8> {
        let result: TemporalRsPlainDateTimeWeekOfYearResult =
            rt::same_bytes(temporal_rs_plain_date_time_week_of_year(Self::as_ffi(this)));
        if result.is_ok {
            optional::<u8>::from_v_ref(result.ok)
        } else {
            optional::<u8>::from_nullopt_t_nullopt_t(NULLOPT)
        }
    }

    #[inline]
    pub unsafe fn year_of_week(this: *const Self) -> optional<i32> {
        let result: TemporalRsPlainDateTimeYearOfWeekResult =
            rt::same_bytes(temporal_rs_plain_date_time_year_of_week(Self::as_ffi(this)));
        if result.is_ok {
            optional::<i32>::from_v_ref(result.ok)
        } else {
            optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT)
        }
    }

    #[inline]
    pub unsafe fn days_in_week(this: *const Self) -> u16 {
        let result = temporal_rs_plain_date_time_days_in_week(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn days_in_month(this: *const Self) -> u16 {
        let result = temporal_rs_plain_date_time_days_in_month(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn days_in_year(this: *const Self) -> u16 {
        let result = temporal_rs_plain_date_time_days_in_year(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn months_in_year(this: *const Self) -> u16 {
        let result = temporal_rs_plain_date_time_months_in_year(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn in_leap_year(this: *const Self) -> bool {
        let result = temporal_rs_plain_date_time_in_leap_year(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn era(ret: *mut string, this: *const Self) {
        *ret = string::new();
        let _output = rt::guard(ret);
        let mut write = write_from_string(ret);
        temporal_rs_plain_date_time_era(Self::as_ffi(this), &raw mut write);
        core::mem::forget(_output);
    }

    #[inline]
    pub unsafe fn era_year(this: *const Self) -> optional<i32> {
        let result: TemporalRsPlainDateTimeEraYearResult =
            rt::same_bytes(temporal_rs_plain_date_time_era_year(Self::as_ffi(this)));
        if result.is_ok {
            optional::<i32>::from_v_ref(result.ok)
        } else {
            optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT)
        }
    }

    #[inline]
    pub unsafe fn add(
        ret: *mut ResultPlainDateTime,
        this: *const Self,
        duration: *const Duration,
        mut overflow: optional<ArithmeticOverflow>,
    ) {
        let mut result = temporal_rs_plain_date_time_add(
            Self::as_ffi(this),
            Duration::as_ffi(duration),
            rt::same_bytes::<ArithmeticOverflowOption, usize>(if overflow.base.base.base.base.base.has_value() {
                ArithmeticOverflowOption {
                    ok: (*optional::<ArithmeticOverflow>::value_mut(&raw mut overflow)).as_ffi(),
                    is_ok: true,
                }
            } else {
                ArithmeticOverflowOption { ok: 0, is_ok: false }
            }),
        );
        *ret = {
            if result.is_ok {
                ResultPlainDateTime::new(
                    &mut rt::scoped(Ok::<unique_ptr<Self, default_delete<Self>>>::new(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_p(Self::from_ffi(*result.ok())))
                            .0,
                    ))
                    .0,
                )
            } else {
                ResultPlainDateTime::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(
                    *result.err(),
                )))
            }
        };
    }

    #[inline]
    pub unsafe fn subtract(
        ret: *mut ResultPlainDateTime,
        this: *const Self,
        duration: *const Duration,
        mut overflow: optional<ArithmeticOverflow>,
    ) {
        let mut result = temporal_rs_plain_date_time_subtract(
            Self::as_ffi(this),
            Duration::as_ffi(duration),
            rt::same_bytes::<ArithmeticOverflowOption, usize>(if overflow.base.base.base.base.base.has_value() {
                ArithmeticOverflowOption {
                    ok: (*optional::<ArithmeticOverflow>::value_mut(&raw mut overflow)).as_ffi(),
                    is_ok: true,
                }
            } else {
                ArithmeticOverflowOption { ok: 0, is_ok: false }
            }),
        );
        *ret = {
            if result.is_ok {
                ResultPlainDateTime::new(
                    &mut rt::scoped(Ok::<unique_ptr<Self, default_delete<Self>>>::new(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_p(Self::from_ffi(*result.ok())))
                            .0,
                    ))
                    .0,
                )
            } else {
                ResultPlainDateTime::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(
                    *result.err(),
                )))
            }
        };
    }

    #[inline]
    pub unsafe fn until(ret: *mut ResultDuration, this: *const Self, other: *const Self, settings: DifferenceSettings) {
        let mut result = temporal_rs_plain_date_time_until(
            Self::as_ffi(this),
            Self::as_ffi(other),
            DifferenceSettings::as_ffi(&raw const settings),
        );
        *ret = {
            if result.is_ok {
                ResultDuration::new(
                    &mut rt::scoped(Ok::<unique_ptr<Duration, default_delete<Duration>>>::new(
                        &mut rt::scoped(unique_ptr::<Duration, default_delete<Duration>>::with_p(Duration::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    ))
                    .0,
                )
            } else {
                ResultDuration::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn since(ret: *mut ResultDuration, this: *const Self, other: *const Self, settings: DifferenceSettings) {
        let mut result = temporal_rs_plain_date_time_since(
            Self::as_ffi(this),
            Self::as_ffi(other),
            DifferenceSettings::as_ffi(&raw const settings),
        );
        *ret = {
            if result.is_ok {
                ResultDuration::new(
                    &mut rt::scoped(Ok::<unique_ptr<Duration, default_delete<Duration>>>::new(
                        &mut rt::scoped(unique_ptr::<Duration, default_delete<Duration>>::with_p(Duration::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    ))
                    .0,
                )
            } else {
                ResultDuration::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, other: *const Self) -> bool {
        let result = temporal_rs_plain_date_time_equals(Self::as_ffi(this), Self::as_ffi(other));
        result
    }

    #[inline]
    pub unsafe fn compare(one: *const Self, two: *const Self) -> i8 {
        let result = temporal_rs_plain_date_time_compare(Self::as_ffi(one), Self::as_ffi(two));
        result
    }

    #[inline]
    pub unsafe fn round(ret: *mut ResultPlainDateTime, this: *const Self, options: RoundingOptions) {
        let mut result =
            temporal_rs_plain_date_time_round(Self::as_ffi(this), RoundingOptions::as_ffi(&raw const options));
        *ret = {
            if result.is_ok {
                ResultPlainDateTime::new(
                    &mut rt::scoped(Ok::<unique_ptr<Self, default_delete<Self>>>::new(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_p(Self::from_ffi(*result.ok())))
                            .0,
                    ))
                    .0,
                )
            } else {
                ResultPlainDateTime::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(
                    *result.err(),
                )))
            }
        };
    }

    #[inline]
    pub unsafe fn to_plain_date(this: *const Self) -> unique_ptr<PlainDate, default_delete<PlainDate>> {
        let result = temporal_rs_plain_date_time_to_plain_date(Self::as_ffi(this));
        unique_ptr::with_p(PlainDate::from_ffi(result))
    }

    #[inline]
    pub unsafe fn to_plain_time(this: *const Self) -> unique_ptr<PlainTime, default_delete<PlainTime>> {
        let result = temporal_rs_plain_date_time_to_plain_time(Self::as_ffi(this));
        unique_ptr::with_p(PlainTime::from_ffi(result))
    }

    #[inline]
    pub unsafe fn to_zoned_date_time_with_provider(
        ret: *mut ResultZonedDateTime,
        this: *const Self,
        time_zone: TimeZone,
        disambiguation: Disambiguation,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_plain_date_time_to_zoned_date_time_with_provider(
            Self::as_ffi(this),
            TimeZone::as_ffi(&raw const time_zone),
            disambiguation.as_ffi(),
            Provider::as_ffi(p),
        );
        *ret = {
            if result.is_ok {
                ResultZonedDateTime::new(&mut rt::scoped(Ok::<unique_ptr<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime>>>::new(&mut rt::scoped(unique_ptr::<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime>>::with_p(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime::from_ffi(*result.ok()))).0)).0)
            } else {
                ResultZonedDateTime::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(
                    *result.err(),
                )))
            }
        };
    }

    #[inline]
    pub unsafe fn epoch_ms_for_utc(this: *const Self) -> result<isize, TemporalError, VariantIsize> {
        let mut result = temporal_rs_plain_date_time_epoch_ms_for_utc(Self::as_ffi(this));
        if result.is_ok {
            result::<isize, TemporalError, VariantIsize>::from_ok_move(Ok::<isize>::from_copy(*result.ok()))
        } else {
            result::<isize, TemporalError, VariantIsize>::from_err(&mut Err::<TemporalError>::new(
                &mut TemporalError::from_ffi(*result.err()),
            ))
        }
    }

    #[inline]
    pub unsafe fn to_ixdtf_string(
        ret: *mut result<string, TemporalError, VariantString>,
        this: *const Self,
        options: ToStringRoundingOptions,
        display_calendar: DisplayCalendar,
    ) {
        rt::scoped!(string, output = string::new());
        let mut write = write_from_string(&raw mut output);
        let result = temporal_rs_plain_date_time_to_ixdtf_string(
            Self::as_ffi(this),
            ToStringRoundingOptions::as_ffi(&raw const options),
            display_calendar.as_ffi(),
            &raw mut write,
        );
        *ret = {
            if result.is_ok {
                result::<string, TemporalError, VariantString>::new(
                    &mut rt::scoped(Ok::<string>::new(&raw mut output)).0,
                )
            } else {
                result::<string, TemporalError, VariantString>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(result.err),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn clone(this: *const Self) -> unique_ptr<Self, default_delete<Self>> {
        let result = temporal_rs_plain_date_time_clone(Self::as_ffi(this));
        unique_ptr::with_p(Self::from_ffi(result))
    }

    #[inline]
    pub unsafe fn as_ffi(this: *const Self) -> *const opaque::PlainDateTime { this as *const opaque::PlainDateTime }

    #[inline]
    pub unsafe fn from_ffi(ptr: *mut opaque::PlainDateTime) -> *mut Self { ptr as *mut Self }

    #[inline]
    pub unsafe fn operator_delete(ptr: *mut rt::c_void) {
        temporal_rs_plain_date_time_destroy(ptr as *mut opaque::PlainDateTime);
    }
}

rt::forward!(PlainDateTime as OperatorDelete: operator_delete(ptr: *mut rt::c_void) = Self::operator_delete);
