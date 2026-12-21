// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PlainDate.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PlainDate.hpp

use crate::opaque;
use crate::imports::{
    temporal_rs_plain_date_add, temporal_rs_plain_date_calendar, temporal_rs_plain_date_clone,
    temporal_rs_plain_date_compare, temporal_rs_plain_date_day, temporal_rs_plain_date_day_of_week,
    temporal_rs_plain_date_day_of_year, temporal_rs_plain_date_days_in_month, temporal_rs_plain_date_days_in_week,
    temporal_rs_plain_date_days_in_year, temporal_rs_plain_date_destroy, temporal_rs_plain_date_epoch_ms_for_utc,
    temporal_rs_plain_date_equals, temporal_rs_plain_date_era, temporal_rs_plain_date_era_year,
    temporal_rs_plain_date_from_parsed, temporal_rs_plain_date_from_partial, temporal_rs_plain_date_in_leap_year,
    temporal_rs_plain_date_month, temporal_rs_plain_date_month_code, temporal_rs_plain_date_months_in_year,
    temporal_rs_plain_date_since, temporal_rs_plain_date_subtract, temporal_rs_plain_date_to_ixdtf_string,
    temporal_rs_plain_date_to_plain_date_time, temporal_rs_plain_date_to_plain_month_day,
    temporal_rs_plain_date_to_plain_year_month, temporal_rs_plain_date_to_zoned_date_time_with_provider,
    temporal_rs_plain_date_try_new, temporal_rs_plain_date_until, temporal_rs_plain_date_week_of_year,
    temporal_rs_plain_date_with, temporal_rs_plain_date_with_calendar, temporal_rs_plain_date_year,
    temporal_rs_plain_date_year_of_week,
};
use crate::lib::memory::{OperatorDelete, default_delete, unique_ptr};
use crate::lib::optional::{NULLOPT, optional_2, optional_3};
use crate::lib::string::string;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::AnyCalendarKind::AnyCalendarKind;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ArithmeticOverflow::{ArithmeticOverflow,
ArithmeticOverflowOption};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Calendar::Calendar;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DifferenceSettings::DifferenceSettings;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayCalendar::DisplayCalendar;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedDate::ParsedDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDate::PartialDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainTime::PlainTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{CapiTemporalError,
TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::TimeZone;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{Err,
    Ok, ResultDuration, ResultPlainDate, ResultPlainDateTime, ResultPlainMonthDay, ResultPlainYearMonth, ResultZonedDateTime, result,
write_from_string};
use crate::lib::variant::VariantIsize;
use crate::opaque::{PlainDateTime, PlainMonthDay, PlainYearMonth, ZonedDateTime};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainDate {
    pub _empty: u8,
}

impl PlainDate {
    pub unsafe fn add_plain(p0: *mut ResultPlainDate, p1: *const Self, p2: *const Duration, p3: usize) {
        (*p1).add(Ptr::new(p0), Ptr::new(p2), rt::same_bytes(p3))
    }

    pub unsafe fn subtract_plain(p0: *mut ResultPlainDate, p1: *const Self, p2: *const Duration, p3: usize) {
        (*p1).subtract(Ptr::new(p0), Ptr::new(p2), rt::same_bytes(p3))
    }

    pub unsafe fn until_plain(p0: *mut ResultDuration, p1: *const Self, p2: *const Self, p3: DifferenceSettings) {
        (*p1).until(Ptr::new(p0), Ptr::new(p2), p3)
    }

    pub unsafe fn since_plain(p0: *mut ResultDuration, p1: *const Self, p2: *const Self, p3: DifferenceSettings) {
        (*p1).since(Ptr::new(p0), Ptr::new(p2), p3)
    }

    pub unsafe fn to_plain_month_day_plain(p0: *mut ResultPlainMonthDay, p1: *const Self) {
        (*p1).to_plain_month_day(Ptr::new(p0))
    }

    pub unsafe fn to_plain_year_month_plain(p0: *mut ResultPlainYearMonth, p1: *const Self) {
        (*p1).to_plain_year_month(Ptr::new(p0))
    }

    pub unsafe fn to_ixdtf_string_plain(p0: *mut string, p1: *const Self, p2: u32) {
        (*p1).to_ixdtf_string(Ptr::new(p0), rt::same_bytes(p2))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateTryNewResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateTryNewResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainDate>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainDate>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateFromPartialResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateFromPartialResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainDate>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainDate>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateFromParsedResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateFromParsedResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainDate>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainDate>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateWithResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateWithResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainDate>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainDate>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateAddResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateAddResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainDate>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainDate>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateSubtractResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateSubtractResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainDate>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainDate>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateUntilResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateUntilResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::Duration>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::Duration>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateSinceResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateSinceResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::Duration>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::Duration>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateWeekOfYearResult {
    pub ok: u8,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateYearOfWeekResult {
    pub ok: i32,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateEraYearResult {
    pub ok: i32,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateToPlainDateTimeResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateToPlainDateTimeResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<PlainDateTime>> { Ptr::new(&raw const self.bytes as *mut Ptr<PlainDateTime>) }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateToPlainMonthDayResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateToPlainMonthDayResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<PlainMonthDay>> { Ptr::new(&raw const self.bytes as *mut Ptr<PlainMonthDay>) }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateToPlainYearMonthResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateToPlainYearMonthResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<PlainYearMonth>> { Ptr::new(&raw const self.bytes as *mut Ptr<PlainYearMonth>) }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateToZonedDateTimeWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateToZonedDateTimeWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<ZonedDateTime>> { Ptr::new(&raw const self.bytes as *mut Ptr<ZonedDateTime>) }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateEpochMsForUtcResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateEpochMsForUtcResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<isize> { Ptr::new(&raw const self.bytes as *mut isize) }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

impl PlainDate {
    #[inline]
    pub unsafe fn try_new(ret: Ptr<ResultPlainDate>, year: i32, month: u8, day: u8, calendar: AnyCalendarKind) {
        let result: TemporalRsPlainDateTryNewResult =
            rt::same_bytes(temporal_rs_plain_date_try_new(year, month, day, calendar.as_ffi()));
        *ret.m() = {
            if result.is_ok {
                ResultPlainDate::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainDate::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn from_partial(
        ret: Ptr<ResultPlainDate>,
        partial: PartialDate,
        overflow: optional_3<ArithmeticOverflow>,
    ) {
        let result: TemporalRsPlainDateFromPartialResult = rt::same_bytes(temporal_rs_plain_date_from_partial(
            rt::same_bytes(partial.as_ffi()),
            rt::same_bytes::<ArithmeticOverflowOption, usize>(if overflow.base.has_value() {
                ArithmeticOverflowOption { ok: overflow.value_mut().as_ffi(), is_ok: true }
            } else {
                ArithmeticOverflowOption { ok: 0, is_ok: false }
            }),
        ));
        *ret.m() = {
            if result.is_ok {
                ResultPlainDate::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainDate::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn from_parsed(ret: Ptr<ResultPlainDate>, parsed: Ptr<ParsedDate>) {
        let result: TemporalRsPlainDateFromParsedResult =
            rt::same_bytes(temporal_rs_plain_date_from_parsed(parsed.as_ffi().raw()));
        *ret.m() = {
            if result.is_ok {
                ResultPlainDate::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainDate::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn with(
        &self,
        ret: Ptr<ResultPlainDate>,
        partial: PartialDate,
        overflow: optional_3<ArithmeticOverflow>,
    ) {
        let result: TemporalRsPlainDateWithResult = rt::same_bytes(temporal_rs_plain_date_with(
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
                ResultPlainDate::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainDate::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn with_calendar(&self, calendar: AnyCalendarKind) -> unique_ptr<Self, default_delete<Self>> {
        let result = Ptr::new(temporal_rs_plain_date_with_calendar(self.as_ffi().raw(), calendar.as_ffi()));
        unique_ptr::with_ptr(Self::from_ffi(result))
    }

    #[inline]
    pub unsafe fn calendar(&self) -> Ptr<Calendar> {
        let result = Ptr::new(temporal_rs_plain_date_calendar(self.as_ffi().raw()));
        Calendar::from_ffi(result)
    }

    #[inline]
    pub unsafe fn add(
        &self,
        ret: Ptr<ResultPlainDate>,
        duration: Ptr<Duration>,
        overflow: optional_3<ArithmeticOverflow>,
    ) {
        let result: TemporalRsPlainDateAddResult = rt::same_bytes(temporal_rs_plain_date_add(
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
                ResultPlainDate::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainDate::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn subtract(
        &self,
        ret: Ptr<ResultPlainDate>,
        duration: Ptr<Duration>,
        overflow: optional_3<ArithmeticOverflow>,
    ) {
        let result: TemporalRsPlainDateSubtractResult = rt::same_bytes(temporal_rs_plain_date_subtract(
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
                ResultPlainDate::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainDate::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn until(&self, ret: Ptr<ResultDuration>, other: Ptr<Self>, settings: DifferenceSettings) {
        let result: TemporalRsPlainDateUntilResult =
            rt::same_bytes(temporal_rs_plain_date_until(self.as_ffi().raw(), other.as_ffi().raw(), settings.as_ffi()));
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
        let result: TemporalRsPlainDateSinceResult =
            rt::same_bytes(temporal_rs_plain_date_since(self.as_ffi().raw(), other.as_ffi().raw(), settings.as_ffi()));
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
        let result = temporal_rs_plain_date_equals(self.as_ffi().raw(), other.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn compare(one: Ptr<Self>, two: Ptr<Self>) -> i8 {
        let result = temporal_rs_plain_date_compare(one.as_ffi().raw(), two.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn year(&self) -> i32 {
        let result = temporal_rs_plain_date_year(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn month(&self) -> u8 {
        let result = temporal_rs_plain_date_month(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn month_code(&self, ret: Ptr<string>) {
        *ret.m() = string::new();
        let _output = rt::guard(ret);
        let mut write = write_from_string(ret);
        temporal_rs_plain_date_month_code(self.as_ffi().raw(), write.p().raw());
        core::mem::forget(_output);
    }

    #[inline]
    pub unsafe fn day(&self) -> u8 {
        let result = temporal_rs_plain_date_day(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn day_of_week(&self) -> u16 {
        let result = temporal_rs_plain_date_day_of_week(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn day_of_year(&self) -> u16 {
        let result = temporal_rs_plain_date_day_of_year(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn week_of_year(&self) -> optional_2<u8> {
        let result: TemporalRsPlainDateWeekOfYearResult =
            rt::same_bytes(temporal_rs_plain_date_week_of_year(self.as_ffi().raw()));
        if result.is_ok { optional_2::from_value_2(result.ok) } else { optional_2::<u8>::from_nullopt_t(NULLOPT) }
    }

    #[inline]
    pub unsafe fn year_of_week(&self) -> optional_2<i32> {
        let result: TemporalRsPlainDateYearOfWeekResult =
            rt::same_bytes(temporal_rs_plain_date_year_of_week(self.as_ffi().raw()));
        if result.is_ok { optional_2::from_value_2(result.ok) } else { optional_2::<i32>::from_nullopt_t(NULLOPT) }
    }

    #[inline]
    pub unsafe fn days_in_week(&self) -> u16 {
        let result = temporal_rs_plain_date_days_in_week(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn days_in_month(&self) -> u16 {
        let result = temporal_rs_plain_date_days_in_month(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn days_in_year(&self) -> u16 {
        let result = temporal_rs_plain_date_days_in_year(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn months_in_year(&self) -> u16 {
        let result = temporal_rs_plain_date_months_in_year(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn in_leap_year(&self) -> bool {
        let result = temporal_rs_plain_date_in_leap_year(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn era(&self, ret: Ptr<string>) {
        *ret.m() = string::new();
        let _output = rt::guard(ret);
        let mut write = write_from_string(ret);
        temporal_rs_plain_date_era(self.as_ffi().raw(), write.p().raw());
        core::mem::forget(_output);
    }

    #[inline]
    pub unsafe fn era_year(&self) -> optional_2<i32> {
        let result: TemporalRsPlainDateEraYearResult =
            rt::same_bytes(temporal_rs_plain_date_era_year(self.as_ffi().raw()));
        if result.is_ok { optional_2::from_value_2(result.ok) } else { optional_2::<i32>::from_nullopt_t(NULLOPT) }
    }

    #[inline]
    pub unsafe fn to_plain_date_time(&self, ret: Ptr<ResultPlainDateTime>, time: Ptr<PlainTime>) {
        let result: TemporalRsPlainDateToPlainDateTimeResult =
            rt::same_bytes(temporal_rs_plain_date_to_plain_date_time(
                self.as_ffi().raw(),
                (if !time.is_null() { time.as_ffi() } else { Ptr::<opaque::PlainTime>::null() }).raw(),
            ));
        *ret.m() = {
            if result.is_ok {
                ResultPlainDateTime::new(Ptr::to(&mut rt::scoped(Ok::new(Ptr::to(&mut rt::scoped(unique_ptr::<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::PlainDateTime, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::PlainDateTime>>::with_ptr(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::PlainDateTime::from_ffi(*result.ok()))).0))).0))
            } else {
                ResultPlainDateTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn to_plain_month_day(&self, ret: Ptr<ResultPlainMonthDay>) {
        let result: TemporalRsPlainDateToPlainMonthDayResult =
            rt::same_bytes(temporal_rs_plain_date_to_plain_month_day(self.as_ffi().raw()));
        *ret.m() = {
            if result.is_ok {
                ResultPlainMonthDay::new(Ptr::to(&mut rt::scoped(Ok::new(Ptr::to(&mut rt::scoped(unique_ptr::<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainMonthDay::PlainMonthDay, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainMonthDay::PlainMonthDay>>::with_ptr(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainMonthDay::PlainMonthDay::from_ffi(*result.ok()))).0))).0))
            } else {
                ResultPlainMonthDay::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn to_plain_year_month(&self, ret: Ptr<ResultPlainYearMonth>) {
        let result: TemporalRsPlainDateToPlainYearMonthResult =
            rt::same_bytes(temporal_rs_plain_date_to_plain_year_month(self.as_ffi().raw()));
        *ret.m() = {
            if result.is_ok {
                ResultPlainYearMonth::new(Ptr::to(&mut rt::scoped(Ok::new(Ptr::to(&mut rt::scoped(unique_ptr::<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainYearMonth::PlainYearMonth, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainYearMonth::PlainYearMonth>>::with_ptr(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainYearMonth::PlainYearMonth::from_ffi(*result.ok()))).0))).0))
            } else {
                ResultPlainYearMonth::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn to_zoned_date_time_with_provider(
        &self,
        ret: Ptr<ResultZonedDateTime>,
        time_zone: TimeZone,
        time: Ptr<PlainTime>,
        p: Ptr<Provider>,
    ) {
        let result: TemporalRsPlainDateToZonedDateTimeWithProviderResult =
            rt::same_bytes(temporal_rs_plain_date_to_zoned_date_time_with_provider(
                self.as_ffi().raw(),
                time_zone.as_ffi(),
                (if !time.is_null() { time.as_ffi() } else { Ptr::<opaque::PlainTime>::null() }).raw(),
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
        let result: TemporalRsPlainDateEpochMsForUtcResult =
            rt::same_bytes(temporal_rs_plain_date_epoch_ms_for_utc(self.as_ffi().raw()));
        if result.is_ok {
            result::<isize, TemporalError, VariantIsize>::from_ok_move(Ok::from_copy(*result.ok()))
        } else {
            result::<isize, TemporalError, VariantIsize>::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                &mut TemporalError::from_ffi(*result.err()),
            ))))
        }
    }

    #[inline]
    pub unsafe fn to_ixdtf_string(&self, ret: Ptr<string>, display_calendar: DisplayCalendar) {
        *ret.m() = string::new();
        let _output = rt::guard(ret);
        let mut write = write_from_string(ret);
        temporal_rs_plain_date_to_ixdtf_string(self.as_ffi().raw(), display_calendar.as_ffi(), write.p().raw());
        core::mem::forget(_output);
    }

    #[inline]
    pub unsafe fn clone(&self) -> unique_ptr<Self, default_delete<Self>> {
        let result = Ptr::new(temporal_rs_plain_date_clone(self.as_ffi().raw()));
        unique_ptr::with_ptr(Self::from_ffi(result))
    }

    #[inline]
    pub unsafe fn as_ffi(&self) -> Ptr<opaque::PlainDate> { self.p().cast() }

    #[inline]
    pub unsafe fn from_ffi(ptr: Ptr<opaque::PlainDate>) -> Ptr<Self> { ptr.cast() }

    #[inline]
    pub unsafe fn operator_delete(ptr: Ptr<rt::c_void>) {
        temporal_rs_plain_date_destroy(ptr.raw() as *mut opaque::PlainDate);
    }
}

rt::forward!(PlainDate as OperatorDelete: operator_delete(ptr: Ptr<rt::c_void>) = Self::operator_delete);
