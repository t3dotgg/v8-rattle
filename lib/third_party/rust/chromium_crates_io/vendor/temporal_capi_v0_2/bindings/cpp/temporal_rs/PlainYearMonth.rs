// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PlainYearMonth.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PlainYearMonth.hpp

use crate::opaque;
use crate::imports::{
    temporal_rs_plain_year_month_add, temporal_rs_plain_year_month_calendar, temporal_rs_plain_year_month_clone,
    temporal_rs_plain_year_month_compare, temporal_rs_plain_year_month_days_in_month,
    temporal_rs_plain_year_month_days_in_year, temporal_rs_plain_year_month_destroy,
    temporal_rs_plain_year_month_epoch_ms_for_utc, temporal_rs_plain_year_month_equals,
    temporal_rs_plain_year_month_era, temporal_rs_plain_year_month_era_year, temporal_rs_plain_year_month_from_parsed,
    temporal_rs_plain_year_month_from_partial, temporal_rs_plain_year_month_in_leap_year,
    temporal_rs_plain_year_month_month, temporal_rs_plain_year_month_month_code,
    temporal_rs_plain_year_month_months_in_year, temporal_rs_plain_year_month_since,
    temporal_rs_plain_year_month_subtract, temporal_rs_plain_year_month_to_ixdtf_string,
    temporal_rs_plain_year_month_to_plain_date, temporal_rs_plain_year_month_try_new_with_overflow,
    temporal_rs_plain_year_month_until, temporal_rs_plain_year_month_with, temporal_rs_plain_year_month_year,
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
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDate::{CapiPartialDate,
PartialDate, PartialDateOption};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{CapiTemporalError,
TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatStringView,
Err, Ok, OptionI32, OptionU8, ResultDuration, ResultPlainDate, ResultPlainYearMonth, result, write_from_string};
use crate::lib::variant::VariantIsize;
use crate::opaque::PlainDate;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainYearMonth {
    pub _empty: u8,
}

impl PlainYearMonth {
    pub unsafe fn add_plain(p0: *mut ResultPlainYearMonth, p1: *const Self, p2: *const Duration, p3: u32) {
        (*p1).add(Ptr::new(p0), Ptr::new(p2), rt::same_bytes(p3))
    }

    pub unsafe fn subtract_plain(p0: *mut ResultPlainYearMonth, p1: *const Self, p2: *const Duration, p3: u32) {
        (*p1).subtract(Ptr::new(p0), Ptr::new(p2), rt::same_bytes(p3))
    }

    pub unsafe fn until_plain(p0: *mut ResultDuration, p1: *const Self, p2: *const Self, p3: DifferenceSettings) {
        (*p1).until(Ptr::new(p0), Ptr::new(p2), p3)
    }

    pub unsafe fn since_plain(p0: *mut ResultDuration, p1: *const Self, p2: *const Self, p3: DifferenceSettings) {
        (*p1).since(Ptr::new(p0), Ptr::new(p2), p3)
    }

    pub unsafe fn to_ixdtf_string_plain(p0: *mut string, p1: *const Self, p2: u32) {
        (*p1).to_ixdtf_string(Ptr::new(p0), rt::same_bytes(p2))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainYearMonthTryNewWithOverflowResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainYearMonthTryNewWithOverflowResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainYearMonth>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainYearMonth>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainYearMonthFromPartialResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainYearMonthFromPartialResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainYearMonth>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainYearMonth>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainYearMonthFromParsedResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainYearMonthFromParsedResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainYearMonth>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainYearMonth>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainYearMonthWithResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainYearMonthWithResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainYearMonth>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainYearMonth>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainYearMonthEraYearResult {
    pub ok: i32,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainYearMonthAddResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainYearMonthAddResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainYearMonth>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainYearMonth>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainYearMonthSubtractResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainYearMonthSubtractResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainYearMonth>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainYearMonth>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainYearMonthUntilResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainYearMonthUntilResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::Duration>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::Duration>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainYearMonthSinceResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainYearMonthSinceResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::Duration>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::Duration>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainYearMonthToPlainDateResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainYearMonthToPlainDateResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<PlainDate>> { Ptr::new(&raw const self.bytes as *mut Ptr<PlainDate>) }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainYearMonthEpochMsForUtcResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainYearMonthEpochMsForUtcResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<isize> { Ptr::new(&raw const self.bytes as *mut isize) }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

impl PlainYearMonth {
    #[inline]
    pub unsafe fn try_new_with_overflow(
        ret: Ptr<ResultPlainYearMonth>,
        year: i32,
        month: u8,
        reference_day: optional_2<u8>,
        calendar: AnyCalendarKind,
        overflow: ArithmeticOverflow,
    ) {
        let result: TemporalRsPlainYearMonthTryNewWithOverflowResult =
            rt::same_bytes(temporal_rs_plain_year_month_try_new_with_overflow(
                year,
                month,
                rt::same_bytes::<OptionU8, u16>(if reference_day.has_value() {
                    OptionU8 { ok: *reference_day.value_mut(), is_ok: true }
                } else {
                    OptionU8 { ok: 0, is_ok: false }
                }),
                calendar.as_ffi(),
                overflow.as_ffi(),
            ));
        *ret.m() = {
            if result.is_ok {
                ResultPlainYearMonth::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainYearMonth::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn from_partial(
        ret: Ptr<ResultPlainYearMonth>,
        partial: PartialDate,
        overflow: optional_3<ArithmeticOverflow>,
    ) {
        let result: TemporalRsPlainYearMonthFromPartialResult =
            rt::same_bytes(temporal_rs_plain_year_month_from_partial(
                rt::same_bytes(partial.as_ffi()),
                rt::same_bytes::<ArithmeticOverflowOption, usize>(if overflow.base.has_value() {
                    ArithmeticOverflowOption { ok: overflow.value_mut().as_ffi(), is_ok: true }
                } else {
                    ArithmeticOverflowOption { ok: 0, is_ok: false }
                }),
            ));
        *ret.m() = {
            if result.is_ok {
                ResultPlainYearMonth::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainYearMonth::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn from_parsed(ret: Ptr<ResultPlainYearMonth>, parsed: Ptr<ParsedDate>) {
        let result: TemporalRsPlainYearMonthFromParsedResult =
            rt::same_bytes(temporal_rs_plain_year_month_from_parsed(parsed.as_ffi().raw()));
        *ret.m() = {
            if result.is_ok {
                ResultPlainYearMonth::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainYearMonth::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn with(
        &self,
        ret: Ptr<ResultPlainYearMonth>,
        partial: PartialDate,
        overflow: optional_3<ArithmeticOverflow>,
    ) {
        let result: TemporalRsPlainYearMonthWithResult = rt::same_bytes(temporal_rs_plain_year_month_with(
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
                ResultPlainYearMonth::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainYearMonth::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn year(&self) -> i32 {
        let result = temporal_rs_plain_year_month_year(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn month(&self) -> u8 {
        let result = temporal_rs_plain_year_month_month(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn month_code(&self, ret: Ptr<string>) {
        *ret.m() = string::new();
        let _output = rt::guard(ret);
        let mut write = write_from_string(ret);
        temporal_rs_plain_year_month_month_code(self.as_ffi().raw(), write.p().raw());
        core::mem::forget(_output);
    }

    #[inline]
    pub unsafe fn in_leap_year(&self) -> bool {
        let result = temporal_rs_plain_year_month_in_leap_year(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn days_in_month(&self) -> u16 {
        let result = temporal_rs_plain_year_month_days_in_month(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn days_in_year(&self) -> u16 {
        let result = temporal_rs_plain_year_month_days_in_year(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn months_in_year(&self) -> u16 {
        let result = temporal_rs_plain_year_month_months_in_year(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn era(&self, ret: Ptr<string>) {
        *ret.m() = string::new();
        let _output = rt::guard(ret);
        let mut write = write_from_string(ret);
        temporal_rs_plain_year_month_era(self.as_ffi().raw(), write.p().raw());
        core::mem::forget(_output);
    }

    #[inline]
    pub unsafe fn era_year(&self) -> optional_2<i32> {
        let result: TemporalRsPlainYearMonthEraYearResult =
            rt::same_bytes(temporal_rs_plain_year_month_era_year(self.as_ffi().raw()));
        if result.is_ok { optional_2::from_value_2(result.ok) } else { optional_2::<i32>::from_nullopt_t(NULLOPT) }
    }

    #[inline]
    pub unsafe fn calendar(&self) -> Ptr<Calendar> {
        let result = Ptr::new(temporal_rs_plain_year_month_calendar(self.as_ffi().raw()));
        Calendar::from_ffi(result)
    }

    #[inline]
    pub unsafe fn add(&self, ret: Ptr<ResultPlainYearMonth>, duration: Ptr<Duration>, overflow: ArithmeticOverflow) {
        let result: TemporalRsPlainYearMonthAddResult = rt::same_bytes(temporal_rs_plain_year_month_add(
            self.as_ffi().raw(),
            duration.as_ffi().raw(),
            overflow.as_ffi(),
        ));
        *ret.m() = {
            if result.is_ok {
                ResultPlainYearMonth::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainYearMonth::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn subtract(
        &self,
        ret: Ptr<ResultPlainYearMonth>,
        duration: Ptr<Duration>,
        overflow: ArithmeticOverflow,
    ) {
        let result: TemporalRsPlainYearMonthSubtractResult = rt::same_bytes(temporal_rs_plain_year_month_subtract(
            self.as_ffi().raw(),
            duration.as_ffi().raw(),
            overflow.as_ffi(),
        ));
        *ret.m() = {
            if result.is_ok {
                ResultPlainYearMonth::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainYearMonth::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn until(&self, ret: Ptr<ResultDuration>, other: Ptr<Self>, settings: DifferenceSettings) {
        let result: TemporalRsPlainYearMonthUntilResult = rt::same_bytes(temporal_rs_plain_year_month_until(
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
        let result: TemporalRsPlainYearMonthSinceResult = rt::same_bytes(temporal_rs_plain_year_month_since(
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
        let result = temporal_rs_plain_year_month_equals(self.as_ffi().raw(), other.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn compare(one: Ptr<Self>, two: Ptr<Self>) -> i8 {
        let result = temporal_rs_plain_year_month_compare(one.as_ffi().raw(), two.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn to_plain_date(&self, ret: Ptr<ResultPlainDate>, day: optional_3<PartialDate>) {
        let result: TemporalRsPlainYearMonthToPlainDateResult =
            rt::same_bytes(temporal_rs_plain_year_month_to_plain_date(
                self.as_ffi().raw(),
                rt::same_bytes::<PartialDateOption, rt::InMemory<[u64; 10]>>(if day.base.has_value_2() {
                    PartialDateOption { ok: day.value_mut_partial_date().as_ffi(), is_ok: true }
                } else {
                    PartialDateOption {
                        ok: CapiPartialDate {
                            year: OptionI32 { ok: 0, is_ok: false },
                            month: OptionU8 { ok: 0, is_ok: false },
                            month_code: DiplomatStringView { data: Ptr::null(), len: 0 },
                            day: OptionU8 { ok: 0, is_ok: false },
                            era: DiplomatStringView { data: Ptr::null(), len: 0 },
                            era_year: OptionI32 { ok: 0, is_ok: false },
                            calendar: 0,
                        },
                        is_ok: false,
                    }
                }),
            ));
        *ret.m() = {
            if result.is_ok {
                ResultPlainDate::new(Ptr::to(&mut rt::scoped(Ok::new(Ptr::to(&mut rt::scoped(unique_ptr::<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate>>::with_ptr(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate::from_ffi(*result.ok()))).0))).0))
            } else {
                ResultPlainDate::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn epoch_ms_for_utc(&self) -> result<isize, TemporalError, VariantIsize> {
        let result: TemporalRsPlainYearMonthEpochMsForUtcResult =
            rt::same_bytes(temporal_rs_plain_year_month_epoch_ms_for_utc(self.as_ffi().raw()));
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
        temporal_rs_plain_year_month_to_ixdtf_string(self.as_ffi().raw(), display_calendar.as_ffi(), write.p().raw());
        core::mem::forget(_output);
    }

    #[inline]
    pub unsafe fn clone(&self) -> unique_ptr<Self, default_delete<Self>> {
        let result = Ptr::new(temporal_rs_plain_year_month_clone(self.as_ffi().raw()));
        unique_ptr::with_ptr(Self::from_ffi(result))
    }

    #[inline]
    pub unsafe fn as_ffi(&self) -> Ptr<opaque::PlainYearMonth> { self.p().cast() }

    #[inline]
    pub unsafe fn from_ffi(ptr: Ptr<opaque::PlainYearMonth>) -> Ptr<Self> { ptr.cast() }

    #[inline]
    pub unsafe fn operator_delete(ptr: Ptr<rt::c_void>) {
        temporal_rs_plain_year_month_destroy(ptr.raw() as *mut opaque::PlainYearMonth);
    }
}

rt::forward!(PlainYearMonth as OperatorDelete: operator_delete(ptr: Ptr<rt::c_void>) = Self::operator_delete);
