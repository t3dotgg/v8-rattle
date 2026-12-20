// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PlainDate.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PlainDate.hpp

use crate::imports::{
    temporal_rs_PlainDate_add, temporal_rs_PlainDate_calendar, temporal_rs_PlainDate_clone,
    temporal_rs_PlainDate_compare, temporal_rs_PlainDate_day, temporal_rs_PlainDate_day_of_week,
    temporal_rs_PlainDate_day_of_year, temporal_rs_PlainDate_days_in_month, temporal_rs_PlainDate_days_in_week,
    temporal_rs_PlainDate_days_in_year, temporal_rs_PlainDate_destroy, temporal_rs_PlainDate_epoch_ms_for_utc,
    temporal_rs_PlainDate_equals, temporal_rs_PlainDate_era, temporal_rs_PlainDate_era_year,
    temporal_rs_PlainDate_from_parsed, temporal_rs_PlainDate_from_partial, temporal_rs_PlainDate_in_leap_year,
    temporal_rs_PlainDate_month, temporal_rs_PlainDate_month_code, temporal_rs_PlainDate_months_in_year,
    temporal_rs_PlainDate_since, temporal_rs_PlainDate_subtract, temporal_rs_PlainDate_to_ixdtf_string,
    temporal_rs_PlainDate_to_plain_date_time, temporal_rs_PlainDate_to_plain_month_day,
    temporal_rs_PlainDate_to_plain_year_month, temporal_rs_PlainDate_to_zoned_date_time_with_provider,
    temporal_rs_PlainDate_try_new, temporal_rs_PlainDate_until, temporal_rs_PlainDate_week_of_year,
    temporal_rs_PlainDate_with, temporal_rs_PlainDate_with_calendar, temporal_rs_PlainDate_year,
    temporal_rs_PlainDate_year_of_week,
};
use crate::lib::__memory::unique_ptr::{
    unique_ptr_Duration, unique_ptr_PlainDate, unique_ptr_PlainDateTime, unique_ptr_PlainMonthDay,
    unique_ptr_PlainYearMonth, unique_ptr_ZonedDateTime,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::string::basic_string;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::AnyCalendarKind::temporal_rs_AnyCalendarKind;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ArithmeticOverflow::{ArithmeticOverflow_option,
temporal_rs_ArithmeticOverflow};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Calendar::Calendar;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DifferenceSettings::temporal_rs_DifferenceSettings;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayCalendar::temporal_rs_DisplayCalendar;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedDate::ParsedDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDate::temporal_rs_PartialDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainTime::PlainTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{capi_TemporalError,
temporal_rs_TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::temporal_rs_TimeZone;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{Err_,
Ok_, WriteFromString, result, result_isize_TemporalError};
use crate::opaque::{PlainDateTime, PlainMonthDay, PlainYearMonth, ZonedDateTime};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainDate {
    pub _empty: u8,
}

impl PlainDate {
    pub unsafe fn add_plain(
        p0: *mut result<unique_ptr_PlainDate, temporal_rs_TemporalError>,
        p1: *const Self,
        p2: *const Duration,
        p3: usize,
    ) {
        Self::add(p0, p1, p2, rt::same_bytes(p3))
    }

    pub unsafe fn subtract_plain(
        p0: *mut result<unique_ptr_PlainDate, temporal_rs_TemporalError>,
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
pub struct temporal_rs_PlainDate_try_new_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainDate_try_new_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::PlainDate {
        &raw const self.bytes as *mut *mut crate::opaque::PlainDate
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDate_from_partial_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainDate_from_partial_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::PlainDate {
        &raw const self.bytes as *mut *mut crate::opaque::PlainDate
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDate_from_parsed_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainDate_from_parsed_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::PlainDate {
        &raw const self.bytes as *mut *mut crate::opaque::PlainDate
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDate_with_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainDate_with_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::PlainDate {
        &raw const self.bytes as *mut *mut crate::opaque::PlainDate
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDate_add_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainDate_add_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::PlainDate {
        &raw const self.bytes as *mut *mut crate::opaque::PlainDate
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDate_subtract_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainDate_subtract_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::PlainDate {
        &raw const self.bytes as *mut *mut crate::opaque::PlainDate
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDate_until_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainDate_until_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Duration {
        &raw const self.bytes as *mut *mut crate::opaque::Duration
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDate_since_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainDate_since_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Duration {
        &raw const self.bytes as *mut *mut crate::opaque::Duration
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDate_week_of_year_result {
    pub ok: u8,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDate_year_of_week_result {
    pub ok: i32,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDate_era_year_result {
    pub ok: i32,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDate_to_plain_date_time_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainDate_to_plain_date_time_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut PlainDateTime { &raw const self.bytes as *mut *mut PlainDateTime }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDate_to_plain_month_day_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainDate_to_plain_month_day_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut PlainMonthDay { &raw const self.bytes as *mut *mut PlainMonthDay }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDate_to_plain_year_month_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainDate_to_plain_year_month_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut PlainYearMonth { &raw const self.bytes as *mut *mut PlainYearMonth }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDate_to_zoned_date_time_with_provider_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainDate_to_zoned_date_time_with_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut ZonedDateTime { &raw const self.bytes as *mut *mut ZonedDateTime }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainDate_epoch_ms_for_utc_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainDate_epoch_ms_for_utc_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut isize { &raw const self.bytes as *mut isize }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

impl PlainDate {
    #[inline]
    pub unsafe fn try_new(
        ret: *mut result<unique_ptr_PlainDate, temporal_rs_TemporalError>,
        year: i32,
        month: u8,
        day: u8,
        calendar: temporal_rs_AnyCalendarKind,
    ) {
        let mut result = temporal_rs_PlainDate_try_new(year, month, day, calendar.AsFFI());
        *ret = {
            if result.is_ok {
                <result<unique_ptr_PlainDate, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_PlainDate>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_PlainDate::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_PlainDate, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn from_partial(
        ret: *mut result<unique_ptr_PlainDate, temporal_rs_TemporalError>,
        partial: temporal_rs_PartialDate,
        mut overflow: __Cr_optional_15d95<temporal_rs_ArithmeticOverflow>,
    ) {
        let mut result = temporal_rs_PlainDate_from_partial(
            temporal_rs_PartialDate::AsFFI(&raw const partial),
            rt::same_bytes::<ArithmeticOverflow_option, usize>(
                if overflow.base.base.base.base.base.__Cr_has_value_const_bef97() {
                    ArithmeticOverflow_option {
                        ok: (*__Cr_optional_15d95::<temporal_rs_ArithmeticOverflow>::__Cr_value_f7c19(
                            &raw mut overflow,
                        ))
                        .AsFFI(),
                        is_ok: true,
                    }
                } else {
                    ArithmeticOverflow_option { ok: 0, is_ok: false }
                },
            ),
        );
        *ret = {
            if result.is_ok {
                <result<unique_ptr_PlainDate, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_PlainDate>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_PlainDate::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_PlainDate, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn from_parsed(
        ret: *mut result<unique_ptr_PlainDate, temporal_rs_TemporalError>,
        parsed: *const ParsedDate,
    ) {
        let mut result = temporal_rs_PlainDate_from_parsed(ParsedDate::AsFFI(parsed));
        *ret = {
            if result.is_ok {
                <result<unique_ptr_PlainDate, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_PlainDate>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_PlainDate::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_PlainDate, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn with(
        ret: *mut result<unique_ptr_PlainDate, temporal_rs_TemporalError>,
        this: *const Self,
        partial: temporal_rs_PartialDate,
        mut overflow: __Cr_optional_15d95<temporal_rs_ArithmeticOverflow>,
    ) {
        let mut result = temporal_rs_PlainDate_with(
            Self::AsFFI(this),
            temporal_rs_PartialDate::AsFFI(&raw const partial),
            rt::same_bytes::<ArithmeticOverflow_option, usize>(
                if overflow.base.base.base.base.base.__Cr_has_value_const_bef97() {
                    ArithmeticOverflow_option {
                        ok: (*__Cr_optional_15d95::<temporal_rs_ArithmeticOverflow>::__Cr_value_f7c19(
                            &raw mut overflow,
                        ))
                        .AsFFI(),
                        is_ok: true,
                    }
                } else {
                    ArithmeticOverflow_option { ok: 0, is_ok: false }
                },
            ),
        );
        *ret = {
            if result.is_ok {
                <result<unique_ptr_PlainDate, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_PlainDate>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_PlainDate::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_PlainDate, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn with_calendar(this: *const Self, calendar: temporal_rs_AnyCalendarKind) -> unique_ptr_PlainDate {
        let result = temporal_rs_PlainDate_with_calendar(Self::AsFFI(this), calendar.AsFFI());
        unique_ptr_PlainDate::new_165(Self::FromFFI(result))
    }

    #[inline]
    pub unsafe fn calendar(this: *const Self) -> *const Calendar {
        let result = temporal_rs_PlainDate_calendar(Self::AsFFI(this));
        Calendar::FromFFI(result)
    }

    #[inline]
    pub unsafe fn add(
        ret: *mut result<unique_ptr_PlainDate, temporal_rs_TemporalError>,
        this: *const Self,
        duration: *const Duration,
        mut overflow: __Cr_optional_15d95<temporal_rs_ArithmeticOverflow>,
    ) {
        let mut result = temporal_rs_PlainDate_add(
            Self::AsFFI(this),
            Duration::AsFFI(duration),
            rt::same_bytes::<ArithmeticOverflow_option, usize>(
                if overflow.base.base.base.base.base.__Cr_has_value_const_bef97() {
                    ArithmeticOverflow_option {
                        ok: (*__Cr_optional_15d95::<temporal_rs_ArithmeticOverflow>::__Cr_value_f7c19(
                            &raw mut overflow,
                        ))
                        .AsFFI(),
                        is_ok: true,
                    }
                } else {
                    ArithmeticOverflow_option { ok: 0, is_ok: false }
                },
            ),
        );
        *ret = {
            if result.is_ok {
                <result<unique_ptr_PlainDate, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_PlainDate>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_PlainDate::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_PlainDate, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn subtract(
        ret: *mut result<unique_ptr_PlainDate, temporal_rs_TemporalError>,
        this: *const Self,
        duration: *const Duration,
        mut overflow: __Cr_optional_15d95<temporal_rs_ArithmeticOverflow>,
    ) {
        let mut result = temporal_rs_PlainDate_subtract(
            Self::AsFFI(this),
            Duration::AsFFI(duration),
            rt::same_bytes::<ArithmeticOverflow_option, usize>(
                if overflow.base.base.base.base.base.__Cr_has_value_const_bef97() {
                    ArithmeticOverflow_option {
                        ok: (*__Cr_optional_15d95::<temporal_rs_ArithmeticOverflow>::__Cr_value_f7c19(
                            &raw mut overflow,
                        ))
                        .AsFFI(),
                        is_ok: true,
                    }
                } else {
                    ArithmeticOverflow_option { ok: 0, is_ok: false }
                },
            ),
        );
        *ret = {
            if result.is_ok {
                <result<unique_ptr_PlainDate, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_PlainDate>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_PlainDate::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_PlainDate, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn until(
        ret: *mut result<unique_ptr_Duration, temporal_rs_TemporalError>,
        this: *const Self,
        other: *const Self,
        settings: temporal_rs_DifferenceSettings,
    ) {
        let mut result = temporal_rs_PlainDate_until(
            Self::AsFFI(this),
            Self::AsFFI(other),
            temporal_rs_DifferenceSettings::AsFFI(&raw const settings),
        );
        *ret = {
            if result.is_ok {
                <result<unique_ptr_Duration, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_Duration>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_Duration::new_165(Duration::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_Duration, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn since(
        ret: *mut result<unique_ptr_Duration, temporal_rs_TemporalError>,
        this: *const Self,
        other: *const Self,
        settings: temporal_rs_DifferenceSettings,
    ) {
        let mut result = temporal_rs_PlainDate_since(
            Self::AsFFI(this),
            Self::AsFFI(other),
            temporal_rs_DifferenceSettings::AsFFI(&raw const settings),
        );
        *ret = {
            if result.is_ok {
                <result<unique_ptr_Duration, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_Duration>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_Duration::new_165(Duration::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_Duration, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, other: *const Self) -> bool {
        let result = temporal_rs_PlainDate_equals(Self::AsFFI(this), Self::AsFFI(other));
        result
    }

    #[inline]
    pub unsafe fn compare(one: *const Self, two: *const Self) -> i8 {
        let result = temporal_rs_PlainDate_compare(Self::AsFFI(one), Self::AsFFI(two));
        result
    }

    #[inline]
    pub unsafe fn year(this: *const Self) -> i32 {
        let result = temporal_rs_PlainDate_year(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn month(this: *const Self) -> u8 {
        let result = temporal_rs_PlainDate_month(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn month_code(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::ctor(ret);
        let _output = rt::guard(ret);
        let mut write = WriteFromString(ret);
        temporal_rs_PlainDate_month_code(Self::AsFFI(this), &raw mut write);
        core::mem::forget(_output);
    }

    #[inline]
    pub unsafe fn day(this: *const Self) -> u8 {
        let result = temporal_rs_PlainDate_day(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn day_of_week(this: *const Self) -> u16 {
        let result = temporal_rs_PlainDate_day_of_week(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn day_of_year(this: *const Self) -> u16 {
        let result = temporal_rs_PlainDate_day_of_year(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn week_of_year(this: *const Self) -> __Cr_optional_15d95<u8> {
        let result: temporal_rs_PlainDate_week_of_year_result =
            rt::same_bytes(temporal_rs_PlainDate_week_of_year(Self::AsFFI(this)));
        if result.is_ok {
            __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(result.ok)
        } else {
            __Cr_optional_15d95::<u8>::__Cr_new_nullopt_t_f03a1(nullopt)
        }
    }

    #[inline]
    pub unsafe fn year_of_week(this: *const Self) -> __Cr_optional_15d95<i32> {
        let result: temporal_rs_PlainDate_year_of_week_result =
            rt::same_bytes(temporal_rs_PlainDate_year_of_week(Self::AsFFI(this)));
        if result.is_ok {
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(result.ok)
        } else {
            __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt)
        }
    }

    #[inline]
    pub unsafe fn days_in_week(this: *const Self) -> u16 {
        let result = temporal_rs_PlainDate_days_in_week(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn days_in_month(this: *const Self) -> u16 {
        let result = temporal_rs_PlainDate_days_in_month(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn days_in_year(this: *const Self) -> u16 {
        let result = temporal_rs_PlainDate_days_in_year(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn months_in_year(this: *const Self) -> u16 {
        let result = temporal_rs_PlainDate_months_in_year(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn in_leap_year(this: *const Self) -> bool {
        let result = temporal_rs_PlainDate_in_leap_year(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn era(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::ctor(ret);
        let _output = rt::guard(ret);
        let mut write = WriteFromString(ret);
        temporal_rs_PlainDate_era(Self::AsFFI(this), &raw mut write);
        core::mem::forget(_output);
    }

    #[inline]
    pub unsafe fn era_year(this: *const Self) -> __Cr_optional_15d95<i32> {
        let result: temporal_rs_PlainDate_era_year_result =
            rt::same_bytes(temporal_rs_PlainDate_era_year(Self::AsFFI(this)));
        if result.is_ok {
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(result.ok)
        } else {
            __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt)
        }
    }

    #[inline]
    pub unsafe fn to_plain_date_time(
        ret: *mut result<unique_ptr_PlainDateTime, temporal_rs_TemporalError>,
        this: *const Self,
        time: *const PlainTime,
    ) {
        let mut result = temporal_rs_PlainDate_to_plain_date_time(
            Self::AsFFI(this),
            if !time.is_null() { PlainTime::AsFFI(time) } else { std::ptr::null::<crate::opaque::PlainTime>() },
        );
        *ret = {
            if result.is_ok {
                <result<unique_ptr_PlainDateTime, temporal_rs_TemporalError>>::diplomat_new_T_640c7(&mut rt::scoped(Ok_::<unique_ptr_PlainDateTime>::diplomat_new_T_45ef5(&mut rt::scoped(unique_ptr_PlainDateTime::new_165(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::PlainDateTime::FromFFI(*result.ok()))).0)).0)
            } else {
                <result<unique_ptr_PlainDateTime, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn to_plain_month_day(
        ret: *mut result<unique_ptr_PlainMonthDay, temporal_rs_TemporalError>,
        this: *const Self,
    ) {
        let mut result = temporal_rs_PlainDate_to_plain_month_day(Self::AsFFI(this));
        *ret = {
            if result.is_ok {
                <result<unique_ptr_PlainMonthDay, temporal_rs_TemporalError>>::diplomat_new_T_640c7(&mut rt::scoped(Ok_::<unique_ptr_PlainMonthDay>::diplomat_new_T_45ef5(&mut rt::scoped(unique_ptr_PlainMonthDay::new_165(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainMonthDay::PlainMonthDay::FromFFI(*result.ok()))).0)).0)
            } else {
                <result<unique_ptr_PlainMonthDay, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn to_plain_year_month(
        ret: *mut result<unique_ptr_PlainYearMonth, temporal_rs_TemporalError>,
        this: *const Self,
    ) {
        let mut result = temporal_rs_PlainDate_to_plain_year_month(Self::AsFFI(this));
        *ret = {
            if result.is_ok {
                <result<unique_ptr_PlainYearMonth, temporal_rs_TemporalError>>::diplomat_new_T_640c7(&mut rt::scoped(Ok_::<unique_ptr_PlainYearMonth>::diplomat_new_T_45ef5(&mut rt::scoped(unique_ptr_PlainYearMonth::new_165(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainYearMonth::PlainYearMonth::FromFFI(*result.ok()))).0)).0)
            } else {
                <result<unique_ptr_PlainYearMonth, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(&mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn to_zoned_date_time_with_provider(
        ret: *mut result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>,
        this: *const Self,
        time_zone: temporal_rs_TimeZone,
        time: *const PlainTime,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_PlainDate_to_zoned_date_time_with_provider(
            Self::AsFFI(this),
            temporal_rs_TimeZone::AsFFI(&raw const time_zone),
            if !time.is_null() { PlainTime::AsFFI(time) } else { std::ptr::null::<crate::opaque::PlainTime>() },
            Provider::AsFFI(p),
        );
        *ret = {
            if result.is_ok {
                <result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_T_640c7(&mut rt::scoped(Ok_::<unique_ptr_ZonedDateTime>::diplomat_new_T_45ef5(&mut rt::scoped(unique_ptr_ZonedDateTime::new_165(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime::FromFFI(*result.ok()))).0)).0)
            } else {
                <result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn epoch_ms_for_utc(this: *const Self) -> result_isize_TemporalError {
        let mut result = temporal_rs_PlainDate_epoch_ms_for_utc(Self::AsFFI(this));
        if result.is_ok {
            result_isize_TemporalError::diplomat_new_T_863f9(Ok_::<isize>::new_154(*result.ok()))
        } else {
            result_isize_TemporalError::diplomat_new_Err__TemporalError_ref_96df9(
                &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
            )
        }
    }

    #[inline]
    pub unsafe fn to_ixdtf_string(
        ret: *mut basic_string<i8>,
        this: *const Self,
        display_calendar: temporal_rs_DisplayCalendar,
    ) {
        <basic_string<i8>>::ctor(ret);
        let _output = rt::guard(ret);
        let mut write = WriteFromString(ret);
        temporal_rs_PlainDate_to_ixdtf_string(Self::AsFFI(this), display_calendar.AsFFI(), &raw mut write);
        core::mem::forget(_output);
    }

    #[inline]
    pub unsafe fn clone(this: *const Self) -> unique_ptr_PlainDate {
        let result = temporal_rs_PlainDate_clone(Self::AsFFI(this));
        unique_ptr_PlainDate::new_165(Self::FromFFI(result))
    }

    #[inline]
    pub unsafe fn AsFFI(this: *const Self) -> *const crate::opaque::PlainDate {
        this as *const crate::opaque::PlainDate
    }

    #[inline]
    pub unsafe fn FromFFI(ptr: *mut crate::opaque::PlainDate) -> *mut Self { ptr as *mut Self }

    #[inline]
    pub unsafe fn op_delete(ptr: *mut rt::c_void) {
        temporal_rs_PlainDate_destroy(ptr as *mut crate::opaque::PlainDate);
    }
}
