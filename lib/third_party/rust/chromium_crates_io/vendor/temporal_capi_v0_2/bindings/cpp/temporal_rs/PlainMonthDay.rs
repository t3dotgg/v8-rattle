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
use crate::lib::optional::{OptionalDestructBaseTrue, __optional_storage_base, optional};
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
use crate::src::objects::js_date_time_format;
use crate::src::objects::js_temporal_objects::With;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainMonthDay {
    pub _empty: u8,
}

impl PlainMonthDay {
    pub unsafe fn to_ixdtf_string_plain(p0: *mut string, p1: *const Self, p2: u32) {
        Self::to_ixdtf_string(p0, p1, rt::same_bytes(p2))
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
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainMonthDay {
        &raw const self.bytes as *mut *mut opaque::PlainMonthDay
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainMonthDayFromPartialResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainMonthDayFromPartialResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainMonthDay {
        &raw const self.bytes as *mut *mut opaque::PlainMonthDay
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainMonthDayFromParsedResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainMonthDayFromParsedResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainMonthDay {
        &raw const self.bytes as *mut *mut opaque::PlainMonthDay
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainMonthDayWithResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainMonthDayWithResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainMonthDay {
        &raw const self.bytes as *mut *mut opaque::PlainMonthDay
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainMonthDayToPlainDateResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainMonthDayToPlainDateResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut PlainDate { &raw const self.bytes as *mut *mut PlainDate }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainMonthDayEpochMsForUtcResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainMonthDayEpochMsForUtcResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut isize { &raw const self.bytes as *mut isize }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

impl PlainMonthDay {
    #[inline]
    pub unsafe fn try_new_with_overflow(
        ret: *mut ResultPlainMonthDay,
        month: u8,
        day: u8,
        calendar: AnyCalendarKind,
        overflow: ArithmeticOverflow,
        mut ref_year: optional<i32>,
    ) {
        let mut result = temporal_rs_plain_month_day_try_new_with_overflow(
            month,
            day,
            calendar.as_ffi(),
            overflow.as_ffi(),
            rt::same_bytes::<OptionI32, usize>(if ref_year.base.base.base.base.base.has_value() {
                OptionI32 { ok: *optional::<i32>::value_mut(&raw mut ref_year), is_ok: true }
            } else {
                OptionI32 { ok: 0, is_ok: false }
            }),
        );
        *ret = {
            if result.is_ok {
                ResultPlainMonthDay::new(
                    &mut rt::scoped(Ok::<unique_ptr<Self, default_delete<Self>>>::new(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_p(Self::from_ffi(*result.ok())))
                            .0,
                    ))
                    .0,
                )
            } else {
                ResultPlainMonthDay::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(
                    *result.err(),
                )))
            }
        };
    }

    #[inline]
    pub unsafe fn from_partial(
        ret: *mut ResultPlainMonthDay,
        partial: PartialDate,
        mut overflow: optional<ArithmeticOverflow>,
    ) {
        let mut result = temporal_rs_plain_month_day_from_partial(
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
                ResultPlainMonthDay::new(
                    &mut rt::scoped(Ok::<unique_ptr<Self, default_delete<Self>>>::new(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_p(Self::from_ffi(*result.ok())))
                            .0,
                    ))
                    .0,
                )
            } else {
                ResultPlainMonthDay::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(
                    *result.err(),
                )))
            }
        };
    }

    #[inline]
    pub unsafe fn from_parsed(ret: *mut ResultPlainMonthDay, parsed: *const ParsedDate) {
        let mut result = temporal_rs_plain_month_day_from_parsed(ParsedDate::as_ffi(parsed));
        *ret = {
            if result.is_ok {
                ResultPlainMonthDay::new(
                    &mut rt::scoped(Ok::<unique_ptr<Self, default_delete<Self>>>::new(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_p(Self::from_ffi(*result.ok())))
                            .0,
                    ))
                    .0,
                )
            } else {
                ResultPlainMonthDay::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(
                    *result.err(),
                )))
            }
        };
    }

    #[inline]
    pub unsafe fn with(
        ret: *mut ResultPlainMonthDay,
        this: *const Self,
        partial: PartialDate,
        mut overflow: optional<ArithmeticOverflow>,
    ) {
        let mut result = temporal_rs_plain_month_day_with(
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
                ResultPlainMonthDay::new(
                    &mut rt::scoped(Ok::<unique_ptr<Self, default_delete<Self>>>::new(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_p(Self::from_ffi(*result.ok())))
                            .0,
                    ))
                    .0,
                )
            } else {
                ResultPlainMonthDay::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(
                    *result.err(),
                )))
            }
        };
    }
}

rt::forward!(PlainMonthDay as With<PartialDate>: with(ret: *mut ResultPlainMonthDay, this: *const Self, partial: PartialDate, overflow: optional<ArithmeticOverflow>) = Self::with);

impl PlainMonthDay {
    #[inline]
    pub unsafe fn equals(this: *const Self, other: *const Self) -> bool {
        let result = temporal_rs_plain_month_day_equals(Self::as_ffi(this), Self::as_ffi(other));
        result
    }

    #[inline]
    pub unsafe fn day(this: *const Self) -> u8 {
        let result = temporal_rs_plain_month_day_day(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn calendar(this: *const Self) -> *const Calendar {
        let result = temporal_rs_plain_month_day_calendar(Self::as_ffi(this));
        Calendar::from_ffi(result)
    }
}

rt::forward!(PlainMonthDay as js_date_time_format::Calendar: calendar(this: *const Self) -> *const Calendar = Self::calendar);

impl PlainMonthDay {
    #[inline]
    pub unsafe fn month_code(ret: *mut string, this: *const Self) {
        *ret = string::new();
        let _output = rt::guard(ret);
        let mut write = write_from_string(ret);
        temporal_rs_plain_month_day_month_code(Self::as_ffi(this), &raw mut write);
        core::mem::forget(_output);
    }

    #[inline]
    pub unsafe fn to_plain_date(ret: *mut ResultPlainDate, this: *const Self, mut year: optional<PartialDate>) {
        let mut result = temporal_rs_plain_month_day_to_plain_date(
            Self::as_ffi(this),
            if __optional_storage_base::<PartialDate, OptionalDestructBaseTrue<PartialDate>>::has_value_2(
                &raw const year.base.base.base.base.base,
            ) {
                PartialDateOption {
                    ok: PartialDate::as_ffi(optional::<PartialDate>::value_mut_partial_date(&raw mut year)),
                    is_ok: true,
                }
            } else {
                PartialDateOption {
                    ok: CapiPartialDate {
                        year: OptionI32 { ok: 0, is_ok: false },
                        month: OptionU8 { ok: 0, is_ok: false },
                        month_code: DiplomatStringView { data: std::ptr::null::<i8>(), len: 0 },
                        day: OptionU8 { ok: 0, is_ok: false },
                        era: DiplomatStringView { data: std::ptr::null::<i8>(), len: 0 },
                        era_year: OptionI32 { ok: 0, is_ok: false },
                        calendar: 0,
                    },
                    is_ok: false,
                }
            },
        );
        *ret = {
            if result.is_ok {
                ResultPlainDate::new(&mut rt::scoped(Ok::<unique_ptr<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate>>>::new(&mut rt::scoped(unique_ptr::<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate>>::with_p(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate::from_ffi(*result.ok()))).0)).0)
            } else {
                ResultPlainDate::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn epoch_ms_for_utc(this: *const Self) -> result<isize, TemporalError, VariantIsize> {
        let mut result = temporal_rs_plain_month_day_epoch_ms_for_utc(Self::as_ffi(this));
        if result.is_ok {
            result::<isize, TemporalError, VariantIsize>::from_ok_move(Ok::<isize>::from_copy(*result.ok()))
        } else {
            result::<isize, TemporalError, VariantIsize>::from_err(&mut Err::<TemporalError>::new(
                &mut TemporalError::from_ffi(*result.err()),
            ))
        }
    }

    #[inline]
    pub unsafe fn to_ixdtf_string(ret: *mut string, this: *const Self, display_calendar: DisplayCalendar) {
        *ret = string::new();
        let _output = rt::guard(ret);
        let mut write = write_from_string(ret);
        temporal_rs_plain_month_day_to_ixdtf_string(Self::as_ffi(this), display_calendar.as_ffi(), &raw mut write);
        core::mem::forget(_output);
    }

    #[inline]
    pub unsafe fn clone(this: *const Self) -> unique_ptr<Self, default_delete<Self>> {
        let result = temporal_rs_plain_month_day_clone(Self::as_ffi(this));
        unique_ptr::with_p(Self::from_ffi(result))
    }

    #[inline]
    pub unsafe fn as_ffi(this: *const Self) -> *const opaque::PlainMonthDay { this as *const opaque::PlainMonthDay }

    #[inline]
    pub unsafe fn from_ffi(ptr: *mut opaque::PlainMonthDay) -> *mut Self { ptr as *mut Self }

    #[inline]
    pub unsafe fn operator_delete(ptr: *mut rt::c_void) {
        temporal_rs_plain_month_day_destroy(ptr as *mut opaque::PlainMonthDay);
    }
}

rt::forward!(PlainMonthDay as OperatorDelete: operator_delete(ptr: *mut rt::c_void) = Self::operator_delete);
