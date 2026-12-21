// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PlainMonthDay.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PlainMonthDay.hpp

use crate::opaque;
use crate::imports::{
    temporal_rs_plain_month_day_calendar, temporal_rs_plain_month_day_clone, temporal_rs_plain_month_day_day,
    temporal_rs_plain_month_day_destroy, temporal_rs_plain_month_day_epoch_ms_for_utc,
    temporal_rs_plain_month_day_equals, temporal_rs_plain_month_day_from_parsed,
    temporal_rs_plain_month_day_from_partial, temporal_rs_plain_month_day_month_code,
    temporal_rs_plain_month_day_to_ixdtf_string, temporal_rs_plain_month_day_to_plain_date,
    temporal_rs_plain_month_day_try_new_with_overflow, temporal_rs_plain_month_day_with,
};
use crate::lib::memory::{OperatorDelete, default_delete, unique_ptr};
use crate::lib::optional::{optional_2, optional_3};
use crate::lib::string::string;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::AnyCalendarKind::AnyCalendarKind;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ArithmeticOverflow::{ArithmeticOverflow,
ArithmeticOverflowOption};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Calendar::Calendar;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayCalendar::DisplayCalendar;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedDate::ParsedDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDate::{CapiPartialDate,
PartialDate, PartialDateOption};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{CapiTemporalError,
TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatStringView,
Err, Ok, OptionI32, OptionU8, ResultPlainDate, ResultPlainMonthDay, result, write_from_string};
use crate::lib::variant::VariantIsize;
use crate::opaque::PlainDate;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainMonthDay {
    pub _empty: u8,
}

impl PlainMonthDay {
    pub unsafe fn to_ixdtf_string_plain(p0: *mut string, p1: *const Self, p2: u32) {
        (*p1).to_ixdtf_string(Ptr::new(p0), rt::same_bytes(p2))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainMonthDayTryNewWithOverflowResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainMonthDayTryNewWithOverflowResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainMonthDay>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainMonthDay>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainMonthDayFromPartialResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainMonthDayFromPartialResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainMonthDay>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainMonthDay>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainMonthDayFromParsedResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainMonthDayFromParsedResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainMonthDay>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainMonthDay>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainMonthDayWithResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainMonthDayWithResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainMonthDay>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainMonthDay>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainMonthDayToPlainDateResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainMonthDayToPlainDateResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<PlainDate>> { Ptr::new(&raw const self.bytes as *mut Ptr<PlainDate>) }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainMonthDayEpochMsForUtcResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainMonthDayEpochMsForUtcResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<isize> { Ptr::new(&raw const self.bytes as *mut isize) }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

impl PlainMonthDay {
    #[inline]
    pub unsafe fn try_new_with_overflow(
        ret: Ptr<ResultPlainMonthDay>,
        month: u8,
        day: u8,
        calendar: AnyCalendarKind,
        overflow: ArithmeticOverflow,
        ref_year: optional_2<i32>,
    ) {
        let result: TemporalRsPlainMonthDayTryNewWithOverflowResult =
            rt::same_bytes(temporal_rs_plain_month_day_try_new_with_overflow(
                month,
                day,
                calendar.as_ffi(),
                overflow.as_ffi(),
                rt::same_bytes::<OptionI32, usize>(if ref_year.has_value() {
                    OptionI32 { ok: *ref_year.value_mut(), is_ok: true }
                } else {
                    OptionI32 { ok: 0, is_ok: false }
                }),
            ));
        *ret.m() = {
            if result.is_ok {
                ResultPlainMonthDay::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainMonthDay::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn from_partial(
        ret: Ptr<ResultPlainMonthDay>,
        partial: PartialDate,
        overflow: optional_3<ArithmeticOverflow>,
    ) {
        let result: TemporalRsPlainMonthDayFromPartialResult =
            rt::same_bytes(temporal_rs_plain_month_day_from_partial(
                rt::same_bytes(partial.as_ffi()),
                rt::same_bytes::<ArithmeticOverflowOption, usize>(if overflow.base.has_value() {
                    ArithmeticOverflowOption { ok: overflow.value_mut().as_ffi(), is_ok: true }
                } else {
                    ArithmeticOverflowOption { ok: 0, is_ok: false }
                }),
            ));
        *ret.m() = {
            if result.is_ok {
                ResultPlainMonthDay::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainMonthDay::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn from_parsed(ret: Ptr<ResultPlainMonthDay>, parsed: Ptr<ParsedDate>) {
        let result: TemporalRsPlainMonthDayFromParsedResult =
            rt::same_bytes(temporal_rs_plain_month_day_from_parsed(parsed.as_ffi().raw()));
        *ret.m() = {
            if result.is_ok {
                ResultPlainMonthDay::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainMonthDay::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn with(
        &self,
        ret: Ptr<ResultPlainMonthDay>,
        partial: PartialDate,
        overflow: optional_3<ArithmeticOverflow>,
    ) {
        let result: TemporalRsPlainMonthDayWithResult = rt::same_bytes(temporal_rs_plain_month_day_with(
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
                ResultPlainMonthDay::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainMonthDay::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn equals(&self, other: Ptr<Self>) -> bool {
        let result = temporal_rs_plain_month_day_equals(self.as_ffi().raw(), other.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn day(&self) -> u8 {
        let result = temporal_rs_plain_month_day_day(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn calendar(&self) -> Ptr<Calendar> {
        let result = Ptr::new(temporal_rs_plain_month_day_calendar(self.as_ffi().raw()));
        Calendar::from_ffi(result)
    }

    #[inline]
    pub unsafe fn month_code(&self, ret: Ptr<string>) {
        *ret.m() = string::new();
        let _output = rt::guard(ret);
        let mut write = write_from_string(ret);
        temporal_rs_plain_month_day_month_code(self.as_ffi().raw(), write.p().raw());
        core::mem::forget(_output);
    }

    #[inline]
    pub unsafe fn to_plain_date(&self, ret: Ptr<ResultPlainDate>, year: optional_3<PartialDate>) {
        let result: TemporalRsPlainMonthDayToPlainDateResult =
            rt::same_bytes(temporal_rs_plain_month_day_to_plain_date(
                self.as_ffi().raw(),
                rt::same_bytes::<PartialDateOption, rt::InMemory<[u64; 10]>>(if year.base.has_value_2() {
                    PartialDateOption { ok: year.value_mut_partial_date().as_ffi(), is_ok: true }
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
        let result: TemporalRsPlainMonthDayEpochMsForUtcResult =
            rt::same_bytes(temporal_rs_plain_month_day_epoch_ms_for_utc(self.as_ffi().raw()));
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
        temporal_rs_plain_month_day_to_ixdtf_string(self.as_ffi().raw(), display_calendar.as_ffi(), write.p().raw());
        core::mem::forget(_output);
    }

    #[inline]
    pub unsafe fn clone(&self) -> unique_ptr<Self, default_delete<Self>> {
        let result = Ptr::new(temporal_rs_plain_month_day_clone(self.as_ffi().raw()));
        unique_ptr::with_ptr(Self::from_ffi(result))
    }

    #[inline]
    pub unsafe fn as_ffi(&self) -> Ptr<opaque::PlainMonthDay> { self.p().cast() }

    #[inline]
    pub unsafe fn from_ffi(ptr: Ptr<opaque::PlainMonthDay>) -> Ptr<Self> { ptr.cast() }

    #[inline]
    pub unsafe fn operator_delete(ptr: Ptr<rt::c_void>) {
        temporal_rs_plain_month_day_destroy(ptr.raw() as *mut opaque::PlainMonthDay);
    }
}

rt::forward!(PlainMonthDay as OperatorDelete: operator_delete(ptr: Ptr<rt::c_void>) = Self::operator_delete);
