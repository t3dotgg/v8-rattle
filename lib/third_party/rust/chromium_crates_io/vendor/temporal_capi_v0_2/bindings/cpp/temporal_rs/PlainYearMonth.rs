// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PlainYearMonth.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PlainYearMonth.hpp

use crate::imports::{
    temporal_rs_PlainYearMonth_add, temporal_rs_PlainYearMonth_calendar, temporal_rs_PlainYearMonth_clone,
    temporal_rs_PlainYearMonth_compare, temporal_rs_PlainYearMonth_days_in_month,
    temporal_rs_PlainYearMonth_days_in_year, temporal_rs_PlainYearMonth_destroy,
    temporal_rs_PlainYearMonth_epoch_ms_for_utc, temporal_rs_PlainYearMonth_equals, temporal_rs_PlainYearMonth_era,
    temporal_rs_PlainYearMonth_era_year, temporal_rs_PlainYearMonth_from_parsed,
    temporal_rs_PlainYearMonth_from_partial, temporal_rs_PlainYearMonth_in_leap_year, temporal_rs_PlainYearMonth_month,
    temporal_rs_PlainYearMonth_month_code, temporal_rs_PlainYearMonth_months_in_year, temporal_rs_PlainYearMonth_since,
    temporal_rs_PlainYearMonth_subtract, temporal_rs_PlainYearMonth_to_ixdtf_string,
    temporal_rs_PlainYearMonth_to_plain_date, temporal_rs_PlainYearMonth_try_new_with_overflow,
    temporal_rs_PlainYearMonth_until, temporal_rs_PlainYearMonth_with, temporal_rs_PlainYearMonth_year,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_i32;
use crate::lib::string::string;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::AnyCalendarKind::temporal_rs_AnyCalendarKind;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ArithmeticOverflow::{ArithmeticOverflow_option,
temporal_rs_ArithmeticOverflow};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Calendar::Calendar;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DifferenceSettings::temporal_rs_DifferenceSettings;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayCalendar::temporal_rs_DisplayCalendar;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedDate::ParsedDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDate::{PartialDate_option,
capi_PartialDate, temporal_rs_PartialDate};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{capi_TemporalError,
temporal_rs_TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatStringView,
    Err__TemporalError, Ok__isize, Ok__unique_ptr_Duration, Ok__unique_ptr_PlainDate, Ok__unique_ptr_PlainYearMonth, OptionI32,
OptionU8, WriteFromString, result_6482, result_ad16, result_c981, result_isize_TemporalError};
use crate::opaque::PlainDate;
use crate::src::copies::lib::__memory::unique_ptr::{unique_ptr_Duration, unique_ptr_PlainDate, unique_ptr_PlainYearMonth};
use crate::src::copies::lib::__optional::optional::{
    __optional_storage_base_PartialDate, optional_ArithmeticOverflow, optional_PartialDate, optional_u8,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainYearMonth {
    pub _empty: u8,
}

impl PlainYearMonth {
    pub unsafe fn add_plain(p0: *mut result_6482, p1: *const Self, p2: *const Duration, p3: u32) {
        Self::add(p0, p1, p2, rt::same_bytes(p3))
    }

    pub unsafe fn subtract_plain(p0: *mut result_6482, p1: *const Self, p2: *const Duration, p3: u32) {
        Self::subtract(p0, p1, p2, rt::same_bytes(p3))
    }

    pub unsafe fn to_ixdtf_string_plain(p0: *mut string, p1: *const Self, p2: u32) {
        Self::to_ixdtf_string(p0, p1, rt::same_bytes(p2))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainYearMonth_try_new_with_overflow_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainYearMonth_try_new_with_overflow_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::PlainYearMonth {
        &raw const *self as *mut *mut crate::opaque::PlainYearMonth
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainYearMonth_from_partial_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainYearMonth_from_partial_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::PlainYearMonth {
        &raw const *self as *mut *mut crate::opaque::PlainYearMonth
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainYearMonth_from_parsed_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainYearMonth_from_parsed_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::PlainYearMonth {
        &raw const *self as *mut *mut crate::opaque::PlainYearMonth
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainYearMonth_with_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainYearMonth_with_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::PlainYearMonth {
        &raw const *self as *mut *mut crate::opaque::PlainYearMonth
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainYearMonth_era_year_result {
    pub ok: i32,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainYearMonth_add_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainYearMonth_add_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::PlainYearMonth {
        &raw const *self as *mut *mut crate::opaque::PlainYearMonth
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainYearMonth_subtract_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainYearMonth_subtract_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::PlainYearMonth {
        &raw const *self as *mut *mut crate::opaque::PlainYearMonth
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainYearMonth_until_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainYearMonth_until_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Duration {
        &raw const *self as *mut *mut crate::opaque::Duration
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainYearMonth_since_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainYearMonth_since_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Duration {
        &raw const *self as *mut *mut crate::opaque::Duration
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainYearMonth_to_plain_date_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainYearMonth_to_plain_date_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut PlainDate { &raw const *self as *mut *mut PlainDate }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainYearMonth_epoch_ms_for_utc_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainYearMonth_epoch_ms_for_utc_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut isize { &raw const *self as *mut isize }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

impl PlainYearMonth {
    #[inline]
    pub unsafe fn try_new_with_overflow(
        ret: *mut result_6482,
        year: i32,
        month: u8,
        mut reference_day: optional_u8,
        calendar: temporal_rs_AnyCalendarKind,
        overflow: temporal_rs_ArithmeticOverflow,
    ) {
        let mut result = temporal_rs_PlainYearMonth_try_new_with_overflow(
            year,
            month,
            rt::same_bytes::<OptionU8, u16>(if reference_day.base.base.base.base.base.has_value() {
                OptionU8 { ok: *optional_u8::value(&raw mut reference_day), is_ok: true }
            } else {
                OptionU8 { ok: 0, is_ok: false }
            }),
            calendar.AsFFI(),
            overflow.AsFFI(),
        );
        *ret = {
            if result.is_ok {
                result_6482::new_Ok__unique_ptr_PlainYearMonth_ref(
                    &mut rt::scoped(Ok__unique_ptr_PlainYearMonth::new(
                        &mut rt::scoped(
                            unique_ptr_PlainYearMonth::new_default_delete_PlainYearMonth_0_PlainYearMonth_ptr(
                                Self::FromFFI(*result.ok()),
                            ),
                        )
                        .0,
                    ))
                    .0,
                )
            } else {
                result_6482::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn from_partial(
        ret: *mut result_6482,
        partial: temporal_rs_PartialDate,
        mut overflow: optional_ArithmeticOverflow,
    ) {
        let mut result = temporal_rs_PlainYearMonth_from_partial(
            temporal_rs_PartialDate::AsFFI(&raw const partial),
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
                result_6482::new_Ok__unique_ptr_PlainYearMonth_ref(
                    &mut rt::scoped(Ok__unique_ptr_PlainYearMonth::new(
                        &mut rt::scoped(
                            unique_ptr_PlainYearMonth::new_default_delete_PlainYearMonth_0_PlainYearMonth_ptr(
                                Self::FromFFI(*result.ok()),
                            ),
                        )
                        .0,
                    ))
                    .0,
                )
            } else {
                result_6482::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn from_parsed(ret: *mut result_6482, parsed: *const ParsedDate) {
        let mut result = temporal_rs_PlainYearMonth_from_parsed(ParsedDate::AsFFI(parsed));
        *ret = {
            if result.is_ok {
                result_6482::new_Ok__unique_ptr_PlainYearMonth_ref(
                    &mut rt::scoped(Ok__unique_ptr_PlainYearMonth::new(
                        &mut rt::scoped(
                            unique_ptr_PlainYearMonth::new_default_delete_PlainYearMonth_0_PlainYearMonth_ptr(
                                Self::FromFFI(*result.ok()),
                            ),
                        )
                        .0,
                    ))
                    .0,
                )
            } else {
                result_6482::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn with(
        ret: *mut result_6482,
        this: *const Self,
        partial: temporal_rs_PartialDate,
        mut overflow: optional_ArithmeticOverflow,
    ) {
        let mut result = temporal_rs_PlainYearMonth_with(
            Self::AsFFI(this),
            temporal_rs_PartialDate::AsFFI(&raw const partial),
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
                result_6482::new_Ok__unique_ptr_PlainYearMonth_ref(
                    &mut rt::scoped(Ok__unique_ptr_PlainYearMonth::new(
                        &mut rt::scoped(
                            unique_ptr_PlainYearMonth::new_default_delete_PlainYearMonth_0_PlainYearMonth_ptr(
                                Self::FromFFI(*result.ok()),
                            ),
                        )
                        .0,
                    ))
                    .0,
                )
            } else {
                result_6482::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn year(this: *const Self) -> i32 {
        let result = temporal_rs_PlainYearMonth_year(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn month(this: *const Self) -> u8 {
        let result = temporal_rs_PlainYearMonth_month(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn month_code(ret: *mut string, this: *const Self) {
        string::ctor(ret);
        let _output = rt::guard(ret);
        let mut write = WriteFromString(ret);
        temporal_rs_PlainYearMonth_month_code(Self::AsFFI(this), &raw mut write);
        _output.forget();
    }

    #[inline]
    pub unsafe fn in_leap_year(this: *const Self) -> bool {
        let result = temporal_rs_PlainYearMonth_in_leap_year(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn days_in_month(this: *const Self) -> u16 {
        let result = temporal_rs_PlainYearMonth_days_in_month(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn days_in_year(this: *const Self) -> u16 {
        let result = temporal_rs_PlainYearMonth_days_in_year(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn months_in_year(this: *const Self) -> u16 {
        let result = temporal_rs_PlainYearMonth_months_in_year(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn era(ret: *mut string, this: *const Self) {
        string::ctor(ret);
        let _output = rt::guard(ret);
        let mut write = WriteFromString(ret);
        temporal_rs_PlainYearMonth_era(Self::AsFFI(this), &raw mut write);
        _output.forget();
    }

    #[inline]
    pub unsafe fn era_year(this: *const Self) -> optional_i32 {
        let result: temporal_rs_PlainYearMonth_era_year_result =
            rt::same_bytes(temporal_rs_PlainYearMonth_era_year(Self::AsFFI(this)));
        if result.is_ok {
            optional_i32::__Cr_new_i32_ref_0_i32_ref_389_b1f9e(result.ok)
        } else {
            optional_i32::__Cr_new_nullopt_t_c84d6(nullopt)
        }
    }

    #[inline]
    pub unsafe fn calendar(this: *const Self) -> *const Calendar {
        let result = temporal_rs_PlainYearMonth_calendar(Self::AsFFI(this));
        Calendar::FromFFI(result)
    }

    #[inline]
    pub unsafe fn add(
        ret: *mut result_6482,
        this: *const Self,
        duration: *const Duration,
        overflow: temporal_rs_ArithmeticOverflow,
    ) {
        let mut result = temporal_rs_PlainYearMonth_add(Self::AsFFI(this), Duration::AsFFI(duration), overflow.AsFFI());
        *ret = {
            if result.is_ok {
                result_6482::new_Ok__unique_ptr_PlainYearMonth_ref(
                    &mut rt::scoped(Ok__unique_ptr_PlainYearMonth::new(
                        &mut rt::scoped(
                            unique_ptr_PlainYearMonth::new_default_delete_PlainYearMonth_0_PlainYearMonth_ptr(
                                Self::FromFFI(*result.ok()),
                            ),
                        )
                        .0,
                    ))
                    .0,
                )
            } else {
                result_6482::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn subtract(
        ret: *mut result_6482,
        this: *const Self,
        duration: *const Duration,
        overflow: temporal_rs_ArithmeticOverflow,
    ) {
        let mut result =
            temporal_rs_PlainYearMonth_subtract(Self::AsFFI(this), Duration::AsFFI(duration), overflow.AsFFI());
        *ret = {
            if result.is_ok {
                result_6482::new_Ok__unique_ptr_PlainYearMonth_ref(
                    &mut rt::scoped(Ok__unique_ptr_PlainYearMonth::new(
                        &mut rt::scoped(
                            unique_ptr_PlainYearMonth::new_default_delete_PlainYearMonth_0_PlainYearMonth_ptr(
                                Self::FromFFI(*result.ok()),
                            ),
                        )
                        .0,
                    ))
                    .0,
                )
            } else {
                result_6482::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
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
        let mut result = temporal_rs_PlainYearMonth_until(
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
        let mut result = temporal_rs_PlainYearMonth_since(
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
        let result = temporal_rs_PlainYearMonth_equals(Self::AsFFI(this), Self::AsFFI(other));
        result
    }

    #[inline]
    pub unsafe fn compare(one: *const Self, two: *const Self) -> i8 {
        let result = temporal_rs_PlainYearMonth_compare(Self::AsFFI(one), Self::AsFFI(two));
        result
    }

    #[inline]
    pub unsafe fn to_plain_date(ret: *mut result_ad16, this: *const Self, mut day: optional_PartialDate) {
        let mut result = temporal_rs_PlainYearMonth_to_plain_date(
            Self::AsFFI(this),
            if __optional_storage_base_PartialDate::has_value(&raw const day.base.base.base.base.base) {
                PartialDate_option {
                    ok: temporal_rs_PartialDate::AsFFI(optional_PartialDate::value(&raw mut day)),
                    is_ok: true,
                }
            } else {
                PartialDate_option {
                    ok: capi_PartialDate {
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
                result_ad16::new_Ok__unique_ptr_PlainDate_ref(&mut rt::scoped(Ok__unique_ptr_PlainDate::new(&mut rt::scoped(unique_ptr_PlainDate::new_default_delete_PlainDate_0_PlainDate_ptr(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate::FromFFI(*result.ok()))).0)).0)
            } else {
                result_ad16::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn epoch_ms_for_utc(this: *const Self) -> result_isize_TemporalError {
        let mut result = temporal_rs_PlainYearMonth_epoch_ms_for_utc(Self::AsFFI(this));
        if result.is_ok {
            result_isize_TemporalError::new(Ok__isize::new_isize_void(*result.ok()))
        } else {
            result_isize_TemporalError::new_Err__TemporalError_ref(&mut Err__TemporalError::new(
                &mut temporal_rs_TemporalError::FromFFI(*result.err()),
            ))
        }
    }

    #[inline]
    pub unsafe fn to_ixdtf_string(ret: *mut string, this: *const Self, display_calendar: temporal_rs_DisplayCalendar) {
        string::ctor(ret);
        let _output = rt::guard(ret);
        let mut write = WriteFromString(ret);
        temporal_rs_PlainYearMonth_to_ixdtf_string(Self::AsFFI(this), display_calendar.AsFFI(), &raw mut write);
        _output.forget();
    }

    #[inline]
    pub unsafe fn clone(this: *const Self) -> unique_ptr_PlainYearMonth {
        let result = temporal_rs_PlainYearMonth_clone(Self::AsFFI(this));
        unique_ptr_PlainYearMonth::new_default_delete_PlainYearMonth_0_PlainYearMonth_ptr(Self::FromFFI(result))
    }

    #[inline]
    pub unsafe fn AsFFI(this: *const Self) -> *const crate::opaque::PlainYearMonth {
        this as *const crate::opaque::PlainYearMonth
    }

    #[inline]
    pub unsafe fn FromFFI(ptr: *mut crate::opaque::PlainYearMonth) -> *mut Self { ptr as *mut Self }

    #[inline]
    pub unsafe fn op_delete(ptr: *mut rt::c_void) {
        temporal_rs_PlainYearMonth_destroy(ptr as *mut crate::opaque::PlainYearMonth);
    }
}
