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
use crate::lib::optional::{NULLOPT, optional_2, optional_3};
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
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainDateTime {
    pub _empty: u8,
}

impl PlainDateTime {
    pub unsafe fn add_plain(p0: *mut ResultPlainDateTime, p1: *const Self, p2: *const Duration, p3: usize) {
        (*p1).add(Ptr::new(p0), Ptr::new(p2), rt::same_bytes(p3))
    }

    pub unsafe fn subtract_plain(p0: *mut ResultPlainDateTime, p1: *const Self, p2: *const Duration, p3: usize) {
        (*p1).subtract(Ptr::new(p0), Ptr::new(p2), rt::same_bytes(p3))
    }

    pub unsafe fn until_plain(p0: *mut ResultDuration, p1: *const Self, p2: *const Self, p3: DifferenceSettings) {
        (*p1).until(Ptr::new(p0), Ptr::new(p2), p3)
    }

    pub unsafe fn since_plain(p0: *mut ResultDuration, p1: *const Self, p2: *const Self, p3: DifferenceSettings) {
        (*p1).since(Ptr::new(p0), Ptr::new(p2), p3)
    }

    pub unsafe fn to_plain_date_plain(p0: *const Self) -> unique_ptr<PlainDate, default_delete<PlainDate>> {
        (*p0).to_plain_date()
    }

    pub unsafe fn to_plain_time_plain(p0: *const Self) -> unique_ptr<PlainTime, default_delete<PlainTime>> {
        (*p0).to_plain_time()
    }

    pub unsafe fn to_ixdtf_string_plain(
        p0: *mut result<string, TemporalError, VariantString>,
        p1: *const Self,
        p2: ToStringRoundingOptions,
        p3: u32,
    ) {
        (*p1).to_ixdtf_string(Ptr::new(p0), p2, rt::same_bytes(p3))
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
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainDateTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainDateTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateTimeFromPartialResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateTimeFromPartialResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainDateTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainDateTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateTimeFromParsedResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateTimeFromParsedResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainDateTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainDateTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateTimeWithResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateTimeWithResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainDateTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainDateTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateTimeWithTimeResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateTimeWithTimeResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainDateTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainDateTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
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
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainDateTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainDateTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateTimeSubtractResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateTimeSubtractResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainDateTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainDateTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateTimeUntilResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateTimeUntilResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::Duration>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::Duration>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateTimeSinceResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateTimeSinceResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::Duration>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::Duration>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateTimeRoundResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateTimeRoundResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainDateTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainDateTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateTimeToZonedDateTimeWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateTimeToZonedDateTimeWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<ZonedDateTime>> { Ptr::new(&raw const self.bytes as *mut Ptr<ZonedDateTime>) }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateTimeEpochMsForUtcResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateTimeEpochMsForUtcResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<isize> { Ptr::new(&raw const self.bytes as *mut isize) }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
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
        ret: Ptr<ResultPlainDateTime>,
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
        let result: TemporalRsPlainDateTimeTryNewResult = rt::same_bytes(temporal_rs_plain_date_time_try_new(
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
        ));
        *ret.m() = {
            if result.is_ok {
                ResultPlainDateTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainDateTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn from_partial(
        ret: Ptr<ResultPlainDateTime>,
        partial: PartialDateTime,
        overflow: optional_3<ArithmeticOverflow>,
    ) {
        let result: TemporalRsPlainDateTimeFromPartialResult =
            rt::same_bytes(temporal_rs_plain_date_time_from_partial(
                rt::same_bytes(partial.as_ffi()),
                rt::same_bytes::<ArithmeticOverflowOption, usize>(if overflow.base.has_value() {
                    ArithmeticOverflowOption { ok: overflow.value_mut().as_ffi(), is_ok: true }
                } else {
                    ArithmeticOverflowOption { ok: 0, is_ok: false }
                }),
            ));
        *ret.m() = {
            if result.is_ok {
                ResultPlainDateTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainDateTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn from_parsed(ret: Ptr<ResultPlainDateTime>, parsed: Ptr<ParsedDateTime>) {
        let result: TemporalRsPlainDateTimeFromParsedResult =
            rt::same_bytes(temporal_rs_plain_date_time_from_parsed(parsed.as_ffi().raw()));
        *ret.m() = {
            if result.is_ok {
                ResultPlainDateTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainDateTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn with(
        &self,
        ret: Ptr<ResultPlainDateTime>,
        partial: PartialDateTime,
        overflow: optional_3<ArithmeticOverflow>,
    ) {
        let result: TemporalRsPlainDateTimeWithResult = rt::same_bytes(temporal_rs_plain_date_time_with(
            self.as_ffi().raw(),
            rt::same_bytes(partial.as_ffi()),
            rt::same_bytes::<ArithmeticOverflowOption, usize>(if overflow.base.has_value() {
                ArithmeticOverflowOption { ok: overflow.value_mut().as_ffi(), is_ok: true }
            } else {
                ArithmeticOverflowOption { ok: 0, is_ok: false }
            }),
        ));
        *ret.m() = {
            if result.is_ok {
                ResultPlainDateTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainDateTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn with_time(&self, ret: Ptr<ResultPlainDateTime>, time: Ptr<PlainTime>) {
        let result: TemporalRsPlainDateTimeWithTimeResult = rt::same_bytes(temporal_rs_plain_date_time_with_time(
            self.as_ffi().raw(),
            (if !time.is_null() { time.as_ffi() } else { Ptr::<opaque::PlainTime>::null() }).raw(),
        ));
        *ret.m() = {
            if result.is_ok {
                ResultPlainDateTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainDateTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn with_calendar(&self, calendar: AnyCalendarKind) -> unique_ptr<Self, default_delete<Self>> {
        let result = Ptr::new(temporal_rs_plain_date_time_with_calendar(self.as_ffi().raw(), calendar.as_ffi()));
        unique_ptr::with_ptr(Self::from_ffi(result))
    }

    #[inline]
    pub unsafe fn hour(&self) -> u8 {
        let result = temporal_rs_plain_date_time_hour(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn minute(&self) -> u8 {
        let result = temporal_rs_plain_date_time_minute(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn second(&self) -> u8 {
        let result = temporal_rs_plain_date_time_second(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn millisecond(&self) -> u16 {
        let result = temporal_rs_plain_date_time_millisecond(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn microsecond(&self) -> u16 {
        let result = temporal_rs_plain_date_time_microsecond(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn nanosecond(&self) -> u16 {
        let result = temporal_rs_plain_date_time_nanosecond(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn calendar(&self) -> Ptr<Calendar> {
        let result = Ptr::new(temporal_rs_plain_date_time_calendar(self.as_ffi().raw()));
        Calendar::from_ffi(result)
    }

    #[inline]
    pub unsafe fn year(&self) -> i32 {
        let result = temporal_rs_plain_date_time_year(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn month(&self) -> u8 {
        let result = temporal_rs_plain_date_time_month(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn month_code(&self, ret: Ptr<string>) {
        *ret.m() = string::new();
        let _output = rt::guard(ret);
        let mut write = write_from_string(ret);
        temporal_rs_plain_date_time_month_code(self.as_ffi().raw(), write.p().raw());
        core::mem::forget(_output);
    }

    #[inline]
    pub unsafe fn day(&self) -> u8 {
        let result = temporal_rs_plain_date_time_day(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn day_of_week(&self) -> u16 {
        let result = temporal_rs_plain_date_time_day_of_week(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn day_of_year(&self) -> u16 {
        let result = temporal_rs_plain_date_time_day_of_year(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn week_of_year(&self) -> optional_2<u8> {
        let result: TemporalRsPlainDateTimeWeekOfYearResult =
            rt::same_bytes(temporal_rs_plain_date_time_week_of_year(self.as_ffi().raw()));
        if result.is_ok { optional_2::from_value_2(result.ok) } else { optional_2::<u8>::from_nullopt_t(NULLOPT) }
    }

    #[inline]
    pub unsafe fn year_of_week(&self) -> optional_2<i32> {
        let result: TemporalRsPlainDateTimeYearOfWeekResult =
            rt::same_bytes(temporal_rs_plain_date_time_year_of_week(self.as_ffi().raw()));
        if result.is_ok { optional_2::from_value_2(result.ok) } else { optional_2::<i32>::from_nullopt_t(NULLOPT) }
    }

    #[inline]
    pub unsafe fn days_in_week(&self) -> u16 {
        let result = temporal_rs_plain_date_time_days_in_week(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn days_in_month(&self) -> u16 {
        let result = temporal_rs_plain_date_time_days_in_month(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn days_in_year(&self) -> u16 {
        let result = temporal_rs_plain_date_time_days_in_year(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn months_in_year(&self) -> u16 {
        let result = temporal_rs_plain_date_time_months_in_year(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn in_leap_year(&self) -> bool {
        let result = temporal_rs_plain_date_time_in_leap_year(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn era(&self, ret: Ptr<string>) {
        *ret.m() = string::new();
        let _output = rt::guard(ret);
        let mut write = write_from_string(ret);
        temporal_rs_plain_date_time_era(self.as_ffi().raw(), write.p().raw());
        core::mem::forget(_output);
    }

    #[inline]
    pub unsafe fn era_year(&self) -> optional_2<i32> {
        let result: TemporalRsPlainDateTimeEraYearResult =
            rt::same_bytes(temporal_rs_plain_date_time_era_year(self.as_ffi().raw()));
        if result.is_ok { optional_2::from_value_2(result.ok) } else { optional_2::<i32>::from_nullopt_t(NULLOPT) }
    }

    #[inline]
    pub unsafe fn add(
        &self,
        ret: Ptr<ResultPlainDateTime>,
        duration: Ptr<Duration>,
        overflow: optional_3<ArithmeticOverflow>,
    ) {
        let result: TemporalRsPlainDateTimeAddResult = rt::same_bytes(temporal_rs_plain_date_time_add(
            self.as_ffi().raw(),
            duration.as_ffi().raw(),
            rt::same_bytes::<ArithmeticOverflowOption, usize>(if overflow.base.has_value() {
                ArithmeticOverflowOption { ok: overflow.value_mut().as_ffi(), is_ok: true }
            } else {
                ArithmeticOverflowOption { ok: 0, is_ok: false }
            }),
        ));
        *ret.m() = {
            if result.is_ok {
                ResultPlainDateTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainDateTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn subtract(
        &self,
        ret: Ptr<ResultPlainDateTime>,
        duration: Ptr<Duration>,
        overflow: optional_3<ArithmeticOverflow>,
    ) {
        let result: TemporalRsPlainDateTimeSubtractResult = rt::same_bytes(temporal_rs_plain_date_time_subtract(
            self.as_ffi().raw(),
            duration.as_ffi().raw(),
            rt::same_bytes::<ArithmeticOverflowOption, usize>(if overflow.base.has_value() {
                ArithmeticOverflowOption { ok: overflow.value_mut().as_ffi(), is_ok: true }
            } else {
                ArithmeticOverflowOption { ok: 0, is_ok: false }
            }),
        ));
        *ret.m() = {
            if result.is_ok {
                ResultPlainDateTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainDateTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn until(&self, ret: Ptr<ResultDuration>, other: Ptr<Self>, settings: DifferenceSettings) {
        let result: TemporalRsPlainDateTimeUntilResult = rt::same_bytes(temporal_rs_plain_date_time_until(
            self.as_ffi().raw(),
            other.as_ffi().raw(),
            settings.as_ffi(),
        ));
        *ret.m() = {
            if result.is_ok {
                ResultDuration::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Duration, default_delete<Duration>>::with_ptr(
                            Duration::from_ffi(*result.ok()),
                        ))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultDuration::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn since(&self, ret: Ptr<ResultDuration>, other: Ptr<Self>, settings: DifferenceSettings) {
        let result: TemporalRsPlainDateTimeSinceResult = rt::same_bytes(temporal_rs_plain_date_time_since(
            self.as_ffi().raw(),
            other.as_ffi().raw(),
            settings.as_ffi(),
        ));
        *ret.m() = {
            if result.is_ok {
                ResultDuration::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Duration, default_delete<Duration>>::with_ptr(
                            Duration::from_ffi(*result.ok()),
                        ))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultDuration::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn equals(&self, other: Ptr<Self>) -> bool {
        let result = temporal_rs_plain_date_time_equals(self.as_ffi().raw(), other.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn compare(one: Ptr<Self>, two: Ptr<Self>) -> i8 {
        let result = temporal_rs_plain_date_time_compare(one.as_ffi().raw(), two.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn round(&self, ret: Ptr<ResultPlainDateTime>, options: RoundingOptions) {
        let result: TemporalRsPlainDateTimeRoundResult =
            rt::same_bytes(temporal_rs_plain_date_time_round(self.as_ffi().raw(), options.as_ffi()));
        *ret.m() = {
            if result.is_ok {
                ResultPlainDateTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainDateTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn to_plain_date(&self) -> unique_ptr<PlainDate, default_delete<PlainDate>> {
        let result = Ptr::new(temporal_rs_plain_date_time_to_plain_date(self.as_ffi().raw()));
        unique_ptr::with_ptr(PlainDate::from_ffi(result))
    }

    #[inline]
    pub unsafe fn to_plain_time(&self) -> unique_ptr<PlainTime, default_delete<PlainTime>> {
        let result = Ptr::new(temporal_rs_plain_date_time_to_plain_time(self.as_ffi().raw()));
        unique_ptr::with_ptr(PlainTime::from_ffi(result))
    }

    #[inline]
    pub unsafe fn to_zoned_date_time_with_provider(
        &self,
        ret: Ptr<ResultZonedDateTime>,
        time_zone: TimeZone,
        disambiguation: Disambiguation,
        p: Ptr<Provider>,
    ) {
        let result: TemporalRsPlainDateTimeToZonedDateTimeWithProviderResult =
            rt::same_bytes(temporal_rs_plain_date_time_to_zoned_date_time_with_provider(
                self.as_ffi().raw(),
                time_zone.as_ffi(),
                disambiguation.as_ffi(),
                p.as_ffi().raw(),
            ));
        *ret.m() = {
            if result.is_ok {
                ResultZonedDateTime::new(Ptr::to(&mut rt::scoped(Ok::new(Ptr::to(&mut rt::scoped(unique_ptr::<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime>>::with_ptr(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime::from_ffi(*result.ok()))).0))).0))
            } else {
                ResultZonedDateTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn epoch_ms_for_utc(&self) -> result<isize, TemporalError, VariantIsize> {
        let result: TemporalRsPlainDateTimeEpochMsForUtcResult =
            rt::same_bytes(temporal_rs_plain_date_time_epoch_ms_for_utc(self.as_ffi().raw()));
        if result.is_ok {
            result::<isize, TemporalError, VariantIsize>::from_ok_move(Ok::from_copy(*result.ok()))
        } else {
            result::<isize, TemporalError, VariantIsize>::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                &mut TemporalError::from_ffi(*result.err()),
            ))))
        }
    }

    #[inline]
    pub unsafe fn to_ixdtf_string(
        &self,
        ret: Ptr<result<string, TemporalError, VariantString>>,
        options: ToStringRoundingOptions,
        display_calendar: DisplayCalendar,
    ) {
        rt::scoped!(string, output = string::new());
        let mut write = write_from_string(output.p());
        let result: TemporalRsPlainDateTimeToIxdtfStringResult =
            rt::same_bytes(temporal_rs_plain_date_time_to_ixdtf_string(
                self.as_ffi().raw(),
                options.as_ffi(),
                display_calendar.as_ffi(),
                write.p().raw(),
            ));
        *ret.m() = {
            if result.is_ok {
                result::<string, TemporalError, VariantString>::new(Ptr::to(&mut rt::scoped(Ok::new(output.p())).0))
            } else {
                result::<string, TemporalError, VariantString>::from_err(Ptr::to(&mut Err::<TemporalError>::new(
                    Ptr::to(&mut TemporalError::from_ffi(result.err)),
                )))
            }
        };
    }

    #[inline]
    pub unsafe fn clone(&self) -> unique_ptr<Self, default_delete<Self>> {
        let result = Ptr::new(temporal_rs_plain_date_time_clone(self.as_ffi().raw()));
        unique_ptr::with_ptr(Self::from_ffi(result))
    }

    #[inline]
    pub unsafe fn as_ffi(&self) -> Ptr<opaque::PlainDateTime> { self.p().cast() }

    #[inline]
    pub unsafe fn from_ffi(ptr: Ptr<opaque::PlainDateTime>) -> Ptr<Self> { ptr.cast() }

    #[inline]
    pub unsafe fn operator_delete(ptr: Ptr<rt::c_void>) {
        temporal_rs_plain_date_time_destroy(ptr.raw() as *mut opaque::PlainDateTime);
    }
}

rt::forward!(PlainDateTime as OperatorDelete: operator_delete(ptr: Ptr<rt::c_void>) = Self::operator_delete);
