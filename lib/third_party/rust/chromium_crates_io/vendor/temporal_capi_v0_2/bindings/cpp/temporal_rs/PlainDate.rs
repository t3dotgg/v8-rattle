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
use crate::lib::memory::{
    UniquePtrDuration, UniquePtrPlainDate, UniquePtrPlainDateTime, UniquePtrPlainMonthDay, UniquePtrPlainYearMonth,
    UniquePtrZonedDateTime, default_delete, unique_ptr,
};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::string::basic_string;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::AnyCalendarKind::AnyCalendarKind;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ArithmeticOverflow::{ArithmeticOverflow,
ArithmeticOverflowOption};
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
Ok, ResultIsize, result, write_from_string};
use crate::opaque::{PlainDateTime, PlainMonthDay, PlainYearMonth, ZonedDateTime};
use crate::src::objects::string_forwarding_table::OperatorDelete;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainDate {
    pub _empty: u8,
}

impl PlainDate {
    pub unsafe fn add_plain(
        p0: *mut result<UniquePtrPlainDate, TemporalError>,
        p1: *const Self,
        p2: *const Duration,
        p3: usize,
    ) {
        Self::add(p0, p1, p2, rt::same_bytes(p3))
    }

    pub unsafe fn subtract_plain(
        p0: *mut result<UniquePtrPlainDate, TemporalError>,
        p1: *const Self,
        p2: *const Duration,
        p3: usize,
    ) {
        Self::subtract(p0, p1, p2, rt::same_bytes(p3))
    }

    pub unsafe fn to_ixdtf_string_plain(p0: *mut basic_string<i8>, p1: *const Self, p2: u32) {
        Self::to_ixdtf_string(p0, p1, rt::same_bytes(p2))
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
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainDate { &raw const self.bytes as *mut *mut opaque::PlainDate }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateFromPartialResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateFromPartialResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainDate { &raw const self.bytes as *mut *mut opaque::PlainDate }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateFromParsedResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateFromParsedResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainDate { &raw const self.bytes as *mut *mut opaque::PlainDate }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateWithResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateWithResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainDate { &raw const self.bytes as *mut *mut opaque::PlainDate }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateAddResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateAddResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainDate { &raw const self.bytes as *mut *mut opaque::PlainDate }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateSubtractResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateSubtractResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainDate { &raw const self.bytes as *mut *mut opaque::PlainDate }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateUntilResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateUntilResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::Duration { &raw const self.bytes as *mut *mut opaque::Duration }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateSinceResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateSinceResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::Duration { &raw const self.bytes as *mut *mut opaque::Duration }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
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
    pub unsafe fn ok(&self) -> *mut *mut PlainDateTime { &raw const self.bytes as *mut *mut PlainDateTime }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateToPlainMonthDayResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateToPlainMonthDayResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut PlainMonthDay { &raw const self.bytes as *mut *mut PlainMonthDay }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateToPlainYearMonthResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateToPlainYearMonthResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut PlainYearMonth { &raw const self.bytes as *mut *mut PlainYearMonth }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateToZonedDateTimeWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateToZonedDateTimeWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut ZonedDateTime { &raw const self.bytes as *mut *mut ZonedDateTime }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainDateEpochMsForUtcResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainDateEpochMsForUtcResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut isize { &raw const self.bytes as *mut isize }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

impl PlainDate {
    #[inline]
    pub unsafe fn try_new(
        ret: *mut result<UniquePtrPlainDate, TemporalError>,
        year: i32,
        month: u8,
        day: u8,
        calendar: AnyCalendarKind,
    ) {
        let mut result = temporal_rs_plain_date_try_new(year, month, day, calendar.as_ffi());
        *ret = {
            if result.is_ok {
                <result<UniquePtrPlainDate, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrPlainDate>::new(
                        &mut rt::scoped(UniquePtrPlainDate::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrPlainDate, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn from_partial(
        ret: *mut result<UniquePtrPlainDate, TemporalError>,
        partial: PartialDate,
        mut overflow: optional<ArithmeticOverflow>,
    ) {
        let mut result = temporal_rs_plain_date_from_partial(
            PartialDate::as_ffi(&raw const partial),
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
                <result<UniquePtrPlainDate, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrPlainDate>::new(
                        &mut rt::scoped(UniquePtrPlainDate::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrPlainDate, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn from_parsed(ret: *mut result<UniquePtrPlainDate, TemporalError>, parsed: *const ParsedDate) {
        let mut result = temporal_rs_plain_date_from_parsed(ParsedDate::as_ffi(parsed));
        *ret = {
            if result.is_ok {
                <result<UniquePtrPlainDate, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrPlainDate>::new(
                        &mut rt::scoped(UniquePtrPlainDate::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrPlainDate, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }
}

pub trait With<T>: Sized {
    unsafe fn with(
        ret: *mut result<unique_ptr<Self, default_delete<Self>>, TemporalError>,
        this: *const Self,
        partial: T,
        overflow: optional<ArithmeticOverflow>,
    );
}

impl PlainDate {
    #[inline]
    pub unsafe fn with(
        ret: *mut result<UniquePtrPlainDate, TemporalError>,
        this: *const Self,
        partial: PartialDate,
        mut overflow: optional<ArithmeticOverflow>,
    ) {
        let mut result = temporal_rs_plain_date_with(
            Self::as_ffi(this),
            PartialDate::as_ffi(&raw const partial),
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
                <result<UniquePtrPlainDate, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrPlainDate>::new(
                        &mut rt::scoped(UniquePtrPlainDate::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrPlainDate, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }
}

impl With<PartialDate> for PlainDate {
    #[inline(always)]
    unsafe fn with(
        ret: *mut result<UniquePtrPlainDate, TemporalError>,
        this: *const Self,
        partial: PartialDate,
        overflow: optional<ArithmeticOverflow>,
    ) {
        PlainDate::with(ret, this, partial, overflow)
    }
}

impl PlainDate {
    #[inline]
    pub unsafe fn with_calendar(this: *const Self, calendar: AnyCalendarKind) -> UniquePtrPlainDate {
        let result = temporal_rs_plain_date_with_calendar(Self::as_ffi(this), calendar.as_ffi());
        UniquePtrPlainDate::with_p(Self::from_ffi(result))
    }
}

pub trait Calendar: Sized {
    unsafe fn calendar(this: *const Self) -> *const crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Calendar::Calendar;
}

impl PlainDate {
    #[inline]
    pub unsafe fn calendar(this: *const Self) -> *const crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Calendar::Calendar{
        let result = temporal_rs_plain_date_calendar(Self::as_ffi(this));
        crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Calendar::Calendar::from_ffi(result)
    }
}

impl Calendar for PlainDate {
    #[inline(always)]
    unsafe fn calendar(this: *const Self) -> *const crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Calendar::Calendar{
        PlainDate::calendar(this)
    }
}

impl PlainDate {
    #[inline]
    pub unsafe fn add(
        ret: *mut result<UniquePtrPlainDate, TemporalError>,
        this: *const Self,
        duration: *const Duration,
        mut overflow: optional<ArithmeticOverflow>,
    ) {
        let mut result = temporal_rs_plain_date_add(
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
                <result<UniquePtrPlainDate, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrPlainDate>::new(
                        &mut rt::scoped(UniquePtrPlainDate::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrPlainDate, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn subtract(
        ret: *mut result<UniquePtrPlainDate, TemporalError>,
        this: *const Self,
        duration: *const Duration,
        mut overflow: optional<ArithmeticOverflow>,
    ) {
        let mut result = temporal_rs_plain_date_subtract(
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
                <result<UniquePtrPlainDate, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrPlainDate>::new(
                        &mut rt::scoped(UniquePtrPlainDate::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrPlainDate, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn until(
        ret: *mut result<UniquePtrDuration, TemporalError>,
        this: *const Self,
        other: *const Self,
        settings: DifferenceSettings,
    ) {
        let mut result = temporal_rs_plain_date_until(
            Self::as_ffi(this),
            Self::as_ffi(other),
            DifferenceSettings::as_ffi(&raw const settings),
        );
        *ret = {
            if result.is_ok {
                <result<UniquePtrDuration, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrDuration>::new(
                        &mut rt::scoped(UniquePtrDuration::with_p(Duration::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrDuration, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn since(
        ret: *mut result<UniquePtrDuration, TemporalError>,
        this: *const Self,
        other: *const Self,
        settings: DifferenceSettings,
    ) {
        let mut result = temporal_rs_plain_date_since(
            Self::as_ffi(this),
            Self::as_ffi(other),
            DifferenceSettings::as_ffi(&raw const settings),
        );
        *ret = {
            if result.is_ok {
                <result<UniquePtrDuration, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrDuration>::new(
                        &mut rt::scoped(UniquePtrDuration::with_p(Duration::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrDuration, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, other: *const Self) -> bool {
        let result = temporal_rs_plain_date_equals(Self::as_ffi(this), Self::as_ffi(other));
        result
    }

    #[inline]
    pub unsafe fn compare(one: *const Self, two: *const Self) -> i8 {
        let result = temporal_rs_plain_date_compare(Self::as_ffi(one), Self::as_ffi(two));
        result
    }
}

pub trait Year: Sized {
    unsafe fn year(this: *const Self) -> i32;
}

impl PlainDate {
    #[inline]
    pub unsafe fn year(this: *const Self) -> i32 {
        let result = temporal_rs_plain_date_year(Self::as_ffi(this));
        result
    }
}

impl Year for PlainDate {
    #[inline(always)]
    unsafe fn year(this: *const Self) -> i32 { PlainDate::year(this) }
}

pub trait Month: Sized {
    unsafe fn month(this: *const Self) -> u8;
}

impl PlainDate {
    #[inline]
    pub unsafe fn month(this: *const Self) -> u8 {
        let result = temporal_rs_plain_date_month(Self::as_ffi(this));
        result
    }
}

impl Month for PlainDate {
    #[inline(always)]
    unsafe fn month(this: *const Self) -> u8 { PlainDate::month(this) }
}

impl PlainDate {
    #[inline]
    pub unsafe fn month_code(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::construct(ret);
        let _output = rt::guard(ret);
        let mut write = write_from_string(ret);
        temporal_rs_plain_date_month_code(Self::as_ffi(this), &raw mut write);
        core::mem::forget(_output);
    }
}

pub trait Day: Sized {
    unsafe fn day(this: *const Self) -> u8;
}

impl PlainDate {
    #[inline]
    pub unsafe fn day(this: *const Self) -> u8 {
        let result = temporal_rs_plain_date_day(Self::as_ffi(this));
        result
    }
}

impl Day for PlainDate {
    #[inline(always)]
    unsafe fn day(this: *const Self) -> u8 { PlainDate::day(this) }
}

impl PlainDate {
    #[inline]
    pub unsafe fn day_of_week(this: *const Self) -> u16 {
        let result = temporal_rs_plain_date_day_of_week(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn day_of_year(this: *const Self) -> u16 {
        let result = temporal_rs_plain_date_day_of_year(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn week_of_year(this: *const Self) -> optional<u8> {
        let result: TemporalRsPlainDateWeekOfYearResult =
            rt::same_bytes(temporal_rs_plain_date_week_of_year(Self::as_ffi(this)));
        if result.is_ok {
            optional::<u8>::from_v_ref(result.ok)
        } else {
            optional::<u8>::from_nullopt_t_nullopt_t(NULLOPT)
        }
    }

    #[inline]
    pub unsafe fn year_of_week(this: *const Self) -> optional<i32> {
        let result: TemporalRsPlainDateYearOfWeekResult =
            rt::same_bytes(temporal_rs_plain_date_year_of_week(Self::as_ffi(this)));
        if result.is_ok {
            optional::<i32>::from_v_ref(result.ok)
        } else {
            optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT)
        }
    }

    #[inline]
    pub unsafe fn days_in_week(this: *const Self) -> u16 {
        let result = temporal_rs_plain_date_days_in_week(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn days_in_month(this: *const Self) -> u16 {
        let result = temporal_rs_plain_date_days_in_month(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn days_in_year(this: *const Self) -> u16 {
        let result = temporal_rs_plain_date_days_in_year(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn months_in_year(this: *const Self) -> u16 {
        let result = temporal_rs_plain_date_months_in_year(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn in_leap_year(this: *const Self) -> bool {
        let result = temporal_rs_plain_date_in_leap_year(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn era(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::construct(ret);
        let _output = rt::guard(ret);
        let mut write = write_from_string(ret);
        temporal_rs_plain_date_era(Self::as_ffi(this), &raw mut write);
        core::mem::forget(_output);
    }

    #[inline]
    pub unsafe fn era_year(this: *const Self) -> optional<i32> {
        let result: TemporalRsPlainDateEraYearResult =
            rt::same_bytes(temporal_rs_plain_date_era_year(Self::as_ffi(this)));
        if result.is_ok {
            optional::<i32>::from_v_ref(result.ok)
        } else {
            optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT)
        }
    }

    #[inline]
    pub unsafe fn to_plain_date_time(
        ret: *mut result<UniquePtrPlainDateTime, TemporalError>,
        this: *const Self,
        time: *const PlainTime,
    ) {
        let mut result = temporal_rs_plain_date_to_plain_date_time(
            Self::as_ffi(this),
            if !time.is_null() { PlainTime::as_ffi(time) } else { std::ptr::null::<opaque::PlainTime>() },
        );
        *ret = {
            if result.is_ok {
                <result<UniquePtrPlainDateTime, TemporalError>>::new(&mut rt::scoped(Ok::<UniquePtrPlainDateTime>::new(&mut rt::scoped(UniquePtrPlainDateTime::with_p(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::PlainDateTime::from_ffi(*result.ok()))).0)).0)
            } else {
                <result<UniquePtrPlainDateTime, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn to_plain_month_day(ret: *mut result<UniquePtrPlainMonthDay, TemporalError>, this: *const Self) {
        let mut result = temporal_rs_plain_date_to_plain_month_day(Self::as_ffi(this));
        *ret = {
            if result.is_ok {
                <result<UniquePtrPlainMonthDay, TemporalError>>::new(&mut rt::scoped(Ok::<UniquePtrPlainMonthDay>::new(&mut rt::scoped(UniquePtrPlainMonthDay::with_p(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainMonthDay::PlainMonthDay::from_ffi(*result.ok()))).0)).0)
            } else {
                <result<UniquePtrPlainMonthDay, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn to_plain_year_month(ret: *mut result<UniquePtrPlainYearMonth, TemporalError>, this: *const Self) {
        let mut result = temporal_rs_plain_date_to_plain_year_month(Self::as_ffi(this));
        *ret = {
            if result.is_ok {
                <result<UniquePtrPlainYearMonth, TemporalError>>::new(&mut rt::scoped(Ok::<UniquePtrPlainYearMonth>::new(&mut rt::scoped(UniquePtrPlainYearMonth::with_p(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainYearMonth::PlainYearMonth::from_ffi(*result.ok()))).0)).0)
            } else {
                <result<UniquePtrPlainYearMonth, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn to_zoned_date_time_with_provider(
        ret: *mut result<UniquePtrZonedDateTime, TemporalError>,
        this: *const Self,
        time_zone: TimeZone,
        time: *const PlainTime,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_plain_date_to_zoned_date_time_with_provider(
            Self::as_ffi(this),
            TimeZone::as_ffi(&raw const time_zone),
            if !time.is_null() { PlainTime::as_ffi(time) } else { std::ptr::null::<opaque::PlainTime>() },
            Provider::as_ffi(p),
        );
        *ret = {
            if result.is_ok {
                <result<UniquePtrZonedDateTime, TemporalError>>::new(&mut rt::scoped(Ok::<UniquePtrZonedDateTime>::new(&mut rt::scoped(UniquePtrZonedDateTime::with_p(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime::from_ffi(*result.ok()))).0)).0)
            } else {
                <result<UniquePtrZonedDateTime, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn epoch_ms_for_utc(this: *const Self) -> ResultIsize {
        let mut result = temporal_rs_plain_date_epoch_ms_for_utc(Self::as_ffi(this));
        if result.is_ok {
            ResultIsize::from_ok_move(Ok::<isize>::from_i(*result.ok()))
        } else {
            ResultIsize::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(*result.err())))
        }
    }

    #[inline]
    pub unsafe fn to_ixdtf_string(ret: *mut basic_string<i8>, this: *const Self, display_calendar: DisplayCalendar) {
        <basic_string<i8>>::construct(ret);
        let _output = rt::guard(ret);
        let mut write = write_from_string(ret);
        temporal_rs_plain_date_to_ixdtf_string(Self::as_ffi(this), display_calendar.as_ffi(), &raw mut write);
        core::mem::forget(_output);
    }

    #[inline]
    pub unsafe fn clone(this: *const Self) -> UniquePtrPlainDate {
        let result = temporal_rs_plain_date_clone(Self::as_ffi(this));
        UniquePtrPlainDate::with_p(Self::from_ffi(result))
    }

    #[inline]
    pub unsafe fn as_ffi(this: *const Self) -> *const opaque::PlainDate { this as *const opaque::PlainDate }

    #[inline]
    pub unsafe fn from_ffi(ptr: *mut opaque::PlainDate) -> *mut Self { ptr as *mut Self }

    #[inline]
    pub unsafe fn operator_delete(ptr: *mut rt::c_void) {
        temporal_rs_plain_date_destroy(ptr as *mut opaque::PlainDate);
    }
}

impl OperatorDelete for PlainDate {
    #[inline(always)]
    unsafe fn operator_delete(ptr: *mut rt::c_void) { PlainDate::operator_delete(ptr) }
}
