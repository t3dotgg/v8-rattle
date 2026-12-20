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
use crate::lib::memory::{UniquePtrDuration, UniquePtrPlainDate, UniquePtrPlainYearMonth};
use crate::lib::optional::{NULLOPT, OptionalStorageBasePartialDate, optional};
use crate::lib::string::basic_string;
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
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::With;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{CapiTemporalError,
TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatStringView,
Err, Ok, OptionI32, OptionU8, ResultIsize, result, write_from_string};
use crate::opaque::PlainDate;
use crate::src::objects::string_forwarding_table::OperatorDelete;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainYearMonth {
    pub _empty: u8,
}

impl PlainYearMonth {
    pub unsafe fn add_plain(
        p0: *mut result<UniquePtrPlainYearMonth, TemporalError>,
        p1: *const Self,
        p2: *const Duration,
        p3: u32,
    ) {
        Self::add(p0, p1, p2, rt::same_bytes(p3))
    }

    pub unsafe fn subtract_plain(
        p0: *mut result<UniquePtrPlainYearMonth, TemporalError>,
        p1: *const Self,
        p2: *const Duration,
        p3: u32,
    ) {
        Self::subtract(p0, p1, p2, rt::same_bytes(p3))
    }

    pub unsafe fn to_ixdtf_string_plain(p0: *mut basic_string<i8>, p1: *const Self, p2: u32) {
        Self::to_ixdtf_string(p0, p1, rt::same_bytes(p2))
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
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainYearMonth {
        &raw const self.bytes as *mut *mut opaque::PlainYearMonth
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainYearMonthFromPartialResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainYearMonthFromPartialResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainYearMonth {
        &raw const self.bytes as *mut *mut opaque::PlainYearMonth
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainYearMonthFromParsedResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainYearMonthFromParsedResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainYearMonth {
        &raw const self.bytes as *mut *mut opaque::PlainYearMonth
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainYearMonthWithResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainYearMonthWithResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainYearMonth {
        &raw const self.bytes as *mut *mut opaque::PlainYearMonth
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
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
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainYearMonth {
        &raw const self.bytes as *mut *mut opaque::PlainYearMonth
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainYearMonthSubtractResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainYearMonthSubtractResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::PlainYearMonth {
        &raw const self.bytes as *mut *mut opaque::PlainYearMonth
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainYearMonthUntilResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainYearMonthUntilResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::Duration { &raw const self.bytes as *mut *mut opaque::Duration }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainYearMonthSinceResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainYearMonthSinceResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::Duration { &raw const self.bytes as *mut *mut opaque::Duration }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainYearMonthToPlainDateResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainYearMonthToPlainDateResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut PlainDate { &raw const self.bytes as *mut *mut PlainDate }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainYearMonthEpochMsForUtcResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainYearMonthEpochMsForUtcResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut isize { &raw const self.bytes as *mut isize }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

impl PlainYearMonth {
    #[inline]
    pub unsafe fn try_new_with_overflow(
        ret: *mut result<UniquePtrPlainYearMonth, TemporalError>,
        year: i32,
        month: u8,
        mut reference_day: optional<u8>,
        calendar: AnyCalendarKind,
        overflow: ArithmeticOverflow,
    ) {
        let mut result = temporal_rs_plain_year_month_try_new_with_overflow(
            year,
            month,
            rt::same_bytes::<OptionU8, u16>(if reference_day.base.base.base.base.base.has_value() {
                OptionU8 { ok: *optional::<u8>::value_mut(&raw mut reference_day), is_ok: true }
            } else {
                OptionU8 { ok: 0, is_ok: false }
            }),
            calendar.as_ffi(),
            overflow.as_ffi(),
        );
        *ret = {
            if result.is_ok {
                <result<UniquePtrPlainYearMonth, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrPlainYearMonth>::new(
                        &mut rt::scoped(UniquePtrPlainYearMonth::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrPlainYearMonth, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn from_partial(
        ret: *mut result<UniquePtrPlainYearMonth, TemporalError>,
        partial: PartialDate,
        mut overflow: optional<ArithmeticOverflow>,
    ) {
        let mut result = temporal_rs_plain_year_month_from_partial(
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
                <result<UniquePtrPlainYearMonth, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrPlainYearMonth>::new(
                        &mut rt::scoped(UniquePtrPlainYearMonth::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrPlainYearMonth, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn from_parsed(ret: *mut result<UniquePtrPlainYearMonth, TemporalError>, parsed: *const ParsedDate) {
        let mut result = temporal_rs_plain_year_month_from_parsed(ParsedDate::as_ffi(parsed));
        *ret = {
            if result.is_ok {
                <result<UniquePtrPlainYearMonth, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrPlainYearMonth>::new(
                        &mut rt::scoped(UniquePtrPlainYearMonth::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrPlainYearMonth, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn with(
        ret: *mut result<UniquePtrPlainYearMonth, TemporalError>,
        this: *const Self,
        partial: PartialDate,
        mut overflow: optional<ArithmeticOverflow>,
    ) {
        let mut result = temporal_rs_plain_year_month_with(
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
                <result<UniquePtrPlainYearMonth, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrPlainYearMonth>::new(
                        &mut rt::scoped(UniquePtrPlainYearMonth::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrPlainYearMonth, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }
}

impl With<PartialDate> for PlainYearMonth {
    #[inline(always)]
    unsafe fn with(
        ret: *mut result<UniquePtrPlainYearMonth, TemporalError>,
        this: *const Self,
        partial: PartialDate,
        overflow: optional<ArithmeticOverflow>,
    ) {
        PlainYearMonth::with(ret, this, partial, overflow)
    }
}

impl PlainYearMonth {
    #[inline]
    pub unsafe fn year(this: *const Self) -> i32 {
        let result = temporal_rs_plain_year_month_year(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn month(this: *const Self) -> u8 {
        let result = temporal_rs_plain_year_month_month(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn month_code(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::construct(ret);
        let _output = rt::guard(ret);
        let mut write = write_from_string(ret);
        temporal_rs_plain_year_month_month_code(Self::as_ffi(this), &raw mut write);
        core::mem::forget(_output);
    }

    #[inline]
    pub unsafe fn in_leap_year(this: *const Self) -> bool {
        let result = temporal_rs_plain_year_month_in_leap_year(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn days_in_month(this: *const Self) -> u16 {
        let result = temporal_rs_plain_year_month_days_in_month(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn days_in_year(this: *const Self) -> u16 {
        let result = temporal_rs_plain_year_month_days_in_year(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn months_in_year(this: *const Self) -> u16 {
        let result = temporal_rs_plain_year_month_months_in_year(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn era(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::construct(ret);
        let _output = rt::guard(ret);
        let mut write = write_from_string(ret);
        temporal_rs_plain_year_month_era(Self::as_ffi(this), &raw mut write);
        core::mem::forget(_output);
    }

    #[inline]
    pub unsafe fn era_year(this: *const Self) -> optional<i32> {
        let result: TemporalRsPlainYearMonthEraYearResult =
            rt::same_bytes(temporal_rs_plain_year_month_era_year(Self::as_ffi(this)));
        if result.is_ok {
            optional::<i32>::from_v_ref(result.ok)
        } else {
            optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT)
        }
    }

    #[inline]
    pub unsafe fn calendar(this: *const Self) -> *const Calendar {
        let result = temporal_rs_plain_year_month_calendar(Self::as_ffi(this));
        Calendar::from_ffi(result)
    }
}

impl crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::Calendar for PlainYearMonth {
    #[inline(always)]
    unsafe fn calendar(this: *const Self) -> *const Calendar { PlainYearMonth::calendar(this) }
}

impl PlainYearMonth {
    #[inline]
    pub unsafe fn add(
        ret: *mut result<UniquePtrPlainYearMonth, TemporalError>,
        this: *const Self,
        duration: *const Duration,
        overflow: ArithmeticOverflow,
    ) {
        let mut result =
            temporal_rs_plain_year_month_add(Self::as_ffi(this), Duration::as_ffi(duration), overflow.as_ffi());
        *ret = {
            if result.is_ok {
                <result<UniquePtrPlainYearMonth, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrPlainYearMonth>::new(
                        &mut rt::scoped(UniquePtrPlainYearMonth::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrPlainYearMonth, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn subtract(
        ret: *mut result<UniquePtrPlainYearMonth, TemporalError>,
        this: *const Self,
        duration: *const Duration,
        overflow: ArithmeticOverflow,
    ) {
        let mut result =
            temporal_rs_plain_year_month_subtract(Self::as_ffi(this), Duration::as_ffi(duration), overflow.as_ffi());
        *ret = {
            if result.is_ok {
                <result<UniquePtrPlainYearMonth, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrPlainYearMonth>::new(
                        &mut rt::scoped(UniquePtrPlainYearMonth::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrPlainYearMonth, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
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
        let mut result = temporal_rs_plain_year_month_until(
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
        let mut result = temporal_rs_plain_year_month_since(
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
        let result = temporal_rs_plain_year_month_equals(Self::as_ffi(this), Self::as_ffi(other));
        result
    }

    #[inline]
    pub unsafe fn compare(one: *const Self, two: *const Self) -> i8 {
        let result = temporal_rs_plain_year_month_compare(Self::as_ffi(one), Self::as_ffi(two));
        result
    }

    #[inline]
    pub unsafe fn to_plain_date(
        ret: *mut result<UniquePtrPlainDate, TemporalError>,
        this: *const Self,
        mut day: optional<PartialDate>,
    ) {
        let mut result = temporal_rs_plain_year_month_to_plain_date(
            Self::as_ffi(this),
            if OptionalStorageBasePartialDate::has_value_3(&raw const day.base.base.base.base.base) {
                PartialDateOption {
                    ok: PartialDate::as_ffi(optional::<PartialDate>::value_mut_partial_date(&raw mut day)),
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
                <result<UniquePtrPlainDate, TemporalError>>::new(&mut rt::scoped(Ok::<UniquePtrPlainDate>::new(&mut rt::scoped(UniquePtrPlainDate::with_p(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate::from_ffi(*result.ok()))).0)).0)
            } else {
                <result<UniquePtrPlainDate, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn epoch_ms_for_utc(this: *const Self) -> ResultIsize {
        let mut result = temporal_rs_plain_year_month_epoch_ms_for_utc(Self::as_ffi(this));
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
        temporal_rs_plain_year_month_to_ixdtf_string(Self::as_ffi(this), display_calendar.as_ffi(), &raw mut write);
        core::mem::forget(_output);
    }

    #[inline]
    pub unsafe fn clone(this: *const Self) -> UniquePtrPlainYearMonth {
        let result = temporal_rs_plain_year_month_clone(Self::as_ffi(this));
        UniquePtrPlainYearMonth::with_p(Self::from_ffi(result))
    }

    #[inline]
    pub unsafe fn as_ffi(this: *const Self) -> *const opaque::PlainYearMonth { this as *const opaque::PlainYearMonth }

    #[inline]
    pub unsafe fn from_ffi(ptr: *mut opaque::PlainYearMonth) -> *mut Self { ptr as *mut Self }

    #[inline]
    pub unsafe fn operator_delete(ptr: *mut rt::c_void) {
        temporal_rs_plain_year_month_destroy(ptr as *mut opaque::PlainYearMonth);
    }
}

impl OperatorDelete for PlainYearMonth {
    #[inline(always)]
    unsafe fn operator_delete(ptr: *mut rt::c_void) { PlainYearMonth::operator_delete(ptr) }
}
