// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ZonedDateTime.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ZonedDateTime.hpp

use crate::imports::{
    temporal_rs_ZonedDateTime_add_with_provider, temporal_rs_ZonedDateTime_calendar, temporal_rs_ZonedDateTime_clone,
    temporal_rs_ZonedDateTime_compare_instant, temporal_rs_ZonedDateTime_day, temporal_rs_ZonedDateTime_day_of_week,
    temporal_rs_ZonedDateTime_day_of_year, temporal_rs_ZonedDateTime_days_in_month,
    temporal_rs_ZonedDateTime_days_in_week, temporal_rs_ZonedDateTime_days_in_year, temporal_rs_ZonedDateTime_destroy,
    temporal_rs_ZonedDateTime_epoch_milliseconds, temporal_rs_ZonedDateTime_epoch_nanoseconds,
    temporal_rs_ZonedDateTime_equals_with_provider, temporal_rs_ZonedDateTime_era, temporal_rs_ZonedDateTime_era_year,
    temporal_rs_ZonedDateTime_from_parsed_with_provider, temporal_rs_ZonedDateTime_from_partial_with_provider,
    temporal_rs_ZonedDateTime_get_time_zone_transition_with_provider, temporal_rs_ZonedDateTime_hour,
    temporal_rs_ZonedDateTime_hours_in_day_with_provider, temporal_rs_ZonedDateTime_in_leap_year,
    temporal_rs_ZonedDateTime_microsecond, temporal_rs_ZonedDateTime_millisecond, temporal_rs_ZonedDateTime_minute,
    temporal_rs_ZonedDateTime_month, temporal_rs_ZonedDateTime_month_code, temporal_rs_ZonedDateTime_months_in_year,
    temporal_rs_ZonedDateTime_nanosecond, temporal_rs_ZonedDateTime_offset,
    temporal_rs_ZonedDateTime_offset_nanoseconds, temporal_rs_ZonedDateTime_round_with_provider,
    temporal_rs_ZonedDateTime_second, temporal_rs_ZonedDateTime_since_with_provider,
    temporal_rs_ZonedDateTime_start_of_day_with_provider, temporal_rs_ZonedDateTime_subtract_with_provider,
    temporal_rs_ZonedDateTime_timezone, temporal_rs_ZonedDateTime_to_instant,
    temporal_rs_ZonedDateTime_to_ixdtf_string_with_provider, temporal_rs_ZonedDateTime_to_plain_date,
    temporal_rs_ZonedDateTime_to_plain_datetime, temporal_rs_ZonedDateTime_to_plain_time,
    temporal_rs_ZonedDateTime_try_new_with_provider, temporal_rs_ZonedDateTime_until_with_provider,
    temporal_rs_ZonedDateTime_week_of_year, temporal_rs_ZonedDateTime_with_calendar,
    temporal_rs_ZonedDateTime_with_plain_time_and_provider, temporal_rs_ZonedDateTime_with_timezone_with_provider,
    temporal_rs_ZonedDateTime_with_with_provider, temporal_rs_ZonedDateTime_year,
    temporal_rs_ZonedDateTime_year_of_week,
};
use crate::lib::__memory::unique_ptr::{
    unique_ptr_Duration, unique_ptr_Instant, unique_ptr_PlainDate, unique_ptr_PlainDateTime, unique_ptr_PlainTime,
    unique_ptr_ZonedDateTime,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::string::basic_string;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::AnyCalendarKind::temporal_rs_AnyCalendarKind;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ArithmeticOverflow::{ArithmeticOverflow_option,
temporal_rs_ArithmeticOverflow};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Calendar::Calendar;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DifferenceSettings::temporal_rs_DifferenceSettings;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Disambiguation::{Disambiguation_option,
temporal_rs_Disambiguation};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayCalendar::temporal_rs_DisplayCalendar;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayOffset::temporal_rs_DisplayOffset;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayTimeZone::temporal_rs_DisplayTimeZone;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::I128Nanoseconds::temporal_rs_I128Nanoseconds;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Instant::Instant;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OffsetDisambiguation::{OffsetDisambiguation_option,
temporal_rs_OffsetDisambiguation};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedZonedDateTime::ParsedZonedDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialZonedDateTime::temporal_rs_PartialZonedDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::PlainDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainTime::PlainTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingOptions::temporal_rs_RoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{capi_TemporalError,
temporal_rs_TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::temporal_rs_TimeZone;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ToStringRoundingOptions::temporal_rs_ToStringRoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TransitionDirection::temporal_rs_TransitionDirection;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{Err_,
Ok_, WriteFromString, result, result_bool_TemporalError, result_f64_TemporalError, result_string_TemporalError};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZonedDateTime {
    pub _empty: u8,
}

impl ZonedDateTime {
    pub unsafe fn to_ixdtf_string_with_provider_plain(
        p0: *mut result_string_TemporalError,
        p1: *const Self,
        p2: u32,
        p3: u32,
        p4: u32,
        p5: temporal_rs_ToStringRoundingOptions,
        p6: *const Provider,
    ) {
        Self::to_ixdtf_string_with_provider(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4), p5, p6)
    }

    pub unsafe fn add_with_provider_plain(
        p0: *mut result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>,
        p1: *const Self,
        p2: *const Duration,
        p3: usize,
        p4: *const Provider,
    ) {
        Self::add_with_provider(p0, p1, p2, rt::same_bytes(p3), p4)
    }

    pub unsafe fn subtract_with_provider_plain(
        p0: *mut result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>,
        p1: *const Self,
        p2: *const Duration,
        p3: usize,
        p4: *const Provider,
    ) {
        Self::subtract_with_provider(p0, p1, p2, rt::same_bytes(p3), p4)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ZonedDateTime_try_new_with_provider_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_ZonedDateTime_try_new_with_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::ZonedDateTime {
        &raw const self.bytes as *mut *mut crate::opaque::ZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ZonedDateTime_from_partial_with_provider_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_ZonedDateTime_from_partial_with_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::ZonedDateTime {
        &raw const self.bytes as *mut *mut crate::opaque::ZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ZonedDateTime_from_parsed_with_provider_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_ZonedDateTime_from_parsed_with_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::ZonedDateTime {
        &raw const self.bytes as *mut *mut crate::opaque::ZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ZonedDateTime_with_with_provider_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_ZonedDateTime_with_with_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::ZonedDateTime {
        &raw const self.bytes as *mut *mut crate::opaque::ZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ZonedDateTime_with_timezone_with_provider_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_ZonedDateTime_with_timezone_with_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::ZonedDateTime {
        &raw const self.bytes as *mut *mut crate::opaque::ZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ZonedDateTime_equals_with_provider_result {
    pub err: capi_TemporalError,
    pub is_ok: bool,
}

impl temporal_rs_ZonedDateTime_equals_with_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut bool { &raw const self.err as *mut bool }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ZonedDateTime_offset_result {
    pub err: capi_TemporalError,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ZonedDateTime_start_of_day_with_provider_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_ZonedDateTime_start_of_day_with_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::ZonedDateTime {
        &raw const self.bytes as *mut *mut crate::opaque::ZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ZonedDateTime_get_time_zone_transition_with_provider_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_ZonedDateTime_get_time_zone_transition_with_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::ZonedDateTime {
        &raw const self.bytes as *mut *mut crate::opaque::ZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ZonedDateTime_hours_in_day_with_provider_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_ZonedDateTime_hours_in_day_with_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut f64 { &raw const self.bytes as *mut f64 }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ZonedDateTime_to_ixdtf_string_with_provider_result {
    pub err: capi_TemporalError,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ZonedDateTime_with_plain_time_and_provider_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_ZonedDateTime_with_plain_time_and_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::ZonedDateTime {
        &raw const self.bytes as *mut *mut crate::opaque::ZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ZonedDateTime_add_with_provider_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_ZonedDateTime_add_with_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::ZonedDateTime {
        &raw const self.bytes as *mut *mut crate::opaque::ZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ZonedDateTime_subtract_with_provider_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_ZonedDateTime_subtract_with_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::ZonedDateTime {
        &raw const self.bytes as *mut *mut crate::opaque::ZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ZonedDateTime_until_with_provider_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_ZonedDateTime_until_with_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Duration {
        &raw const self.bytes as *mut *mut crate::opaque::Duration
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ZonedDateTime_since_with_provider_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_ZonedDateTime_since_with_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Duration {
        &raw const self.bytes as *mut *mut crate::opaque::Duration
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ZonedDateTime_round_with_provider_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_ZonedDateTime_round_with_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::ZonedDateTime {
        &raw const self.bytes as *mut *mut crate::opaque::ZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ZonedDateTime_week_of_year_result {
    pub ok: u8,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ZonedDateTime_year_of_week_result {
    pub ok: i32,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ZonedDateTime_era_year_result {
    pub ok: i32,
    pub is_ok: bool,
}

impl ZonedDateTime {
    #[inline]
    pub unsafe fn try_new_with_provider(
        ret: *mut result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>,
        nanosecond: temporal_rs_I128Nanoseconds,
        calendar: temporal_rs_AnyCalendarKind,
        time_zone: temporal_rs_TimeZone,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_ZonedDateTime_try_new_with_provider(
            nanosecond.AsFFI(),
            calendar.AsFFI(),
            temporal_rs_TimeZone::AsFFI(&raw const time_zone),
            Provider::AsFFI(p),
        );
        *ret = {
            if result.is_ok {
                <result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_ZonedDateTime>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_ZonedDateTime::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn from_partial_with_provider(
        ret: *mut result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>,
        partial: temporal_rs_PartialZonedDateTime,
        mut overflow: __Cr_optional_15d95<temporal_rs_ArithmeticOverflow>,
        mut disambiguation: __Cr_optional_15d95<temporal_rs_Disambiguation>,
        mut offset_option: __Cr_optional_15d95<temporal_rs_OffsetDisambiguation>,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_ZonedDateTime_from_partial_with_provider(
            temporal_rs_PartialZonedDateTime::AsFFI(&raw const partial),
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
            rt::same_bytes::<Disambiguation_option, usize>(
                if disambiguation.base.base.base.base.base.__Cr_has_value_const_bef97() {
                    Disambiguation_option {
                        ok: (*__Cr_optional_15d95::<temporal_rs_Disambiguation>::__Cr_value_f7c19(
                            &raw mut disambiguation,
                        ))
                        .AsFFI(),
                        is_ok: true,
                    }
                } else {
                    Disambiguation_option { ok: 0, is_ok: false }
                },
            ),
            rt::same_bytes::<OffsetDisambiguation_option, usize>(
                if offset_option.base.base.base.base.base.__Cr_has_value_const_bef97() {
                    OffsetDisambiguation_option {
                        ok: (*__Cr_optional_15d95::<temporal_rs_OffsetDisambiguation>::__Cr_value_f7c19(
                            &raw mut offset_option,
                        ))
                        .AsFFI(),
                        is_ok: true,
                    }
                } else {
                    OffsetDisambiguation_option { ok: 0, is_ok: false }
                },
            ),
            Provider::AsFFI(p),
        );
        *ret = {
            if result.is_ok {
                <result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_ZonedDateTime>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_ZonedDateTime::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn from_parsed_with_provider(
        ret: *mut result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>,
        parsed: *const ParsedZonedDateTime,
        disambiguation: temporal_rs_Disambiguation,
        offset_option: temporal_rs_OffsetDisambiguation,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_ZonedDateTime_from_parsed_with_provider(
            ParsedZonedDateTime::AsFFI(parsed),
            disambiguation.AsFFI(),
            offset_option.AsFFI(),
            Provider::AsFFI(p),
        );
        *ret = {
            if result.is_ok {
                <result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_ZonedDateTime>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_ZonedDateTime::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn epoch_milliseconds(this: *const Self) -> isize {
        let result = temporal_rs_ZonedDateTime_epoch_milliseconds(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn epoch_nanoseconds(this: *const Self) -> temporal_rs_I128Nanoseconds {
        let result = temporal_rs_ZonedDateTime_epoch_nanoseconds(Self::AsFFI(this));
        temporal_rs_I128Nanoseconds::FromFFI(result)
    }

    #[inline]
    pub unsafe fn offset_nanoseconds(this: *const Self) -> isize {
        let result = temporal_rs_ZonedDateTime_offset_nanoseconds(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn to_instant(this: *const Self) -> unique_ptr_Instant {
        let result = temporal_rs_ZonedDateTime_to_instant(Self::AsFFI(this));
        unique_ptr_Instant::new_165(Instant::FromFFI(result))
    }

    #[inline]
    pub unsafe fn with_with_provider(
        ret: *mut result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>,
        this: *const Self,
        partial: temporal_rs_PartialZonedDateTime,
        mut disambiguation: __Cr_optional_15d95<temporal_rs_Disambiguation>,
        mut offset_option: __Cr_optional_15d95<temporal_rs_OffsetDisambiguation>,
        mut overflow: __Cr_optional_15d95<temporal_rs_ArithmeticOverflow>,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_ZonedDateTime_with_with_provider(
            Self::AsFFI(this),
            temporal_rs_PartialZonedDateTime::AsFFI(&raw const partial),
            rt::same_bytes::<Disambiguation_option, usize>(
                if disambiguation.base.base.base.base.base.__Cr_has_value_const_bef97() {
                    Disambiguation_option {
                        ok: (*__Cr_optional_15d95::<temporal_rs_Disambiguation>::__Cr_value_f7c19(
                            &raw mut disambiguation,
                        ))
                        .AsFFI(),
                        is_ok: true,
                    }
                } else {
                    Disambiguation_option { ok: 0, is_ok: false }
                },
            ),
            rt::same_bytes::<OffsetDisambiguation_option, usize>(
                if offset_option.base.base.base.base.base.__Cr_has_value_const_bef97() {
                    OffsetDisambiguation_option {
                        ok: (*__Cr_optional_15d95::<temporal_rs_OffsetDisambiguation>::__Cr_value_f7c19(
                            &raw mut offset_option,
                        ))
                        .AsFFI(),
                        is_ok: true,
                    }
                } else {
                    OffsetDisambiguation_option { ok: 0, is_ok: false }
                },
            ),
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
            Provider::AsFFI(p),
        );
        *ret = {
            if result.is_ok {
                <result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_ZonedDateTime>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_ZonedDateTime::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn with_timezone_with_provider(
        ret: *mut result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>,
        this: *const Self,
        zone: temporal_rs_TimeZone,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_ZonedDateTime_with_timezone_with_provider(
            Self::AsFFI(this),
            temporal_rs_TimeZone::AsFFI(&raw const zone),
            Provider::AsFFI(p),
        );
        *ret = {
            if result.is_ok {
                <result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_ZonedDateTime>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_ZonedDateTime::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn timezone(this: *const Self) -> temporal_rs_TimeZone {
        let result = temporal_rs_ZonedDateTime_timezone(Self::AsFFI(this));
        temporal_rs_TimeZone::FromFFI(result)
    }

    #[inline]
    pub unsafe fn compare_instant(this: *const Self, other: *const Self) -> i8 {
        let result = temporal_rs_ZonedDateTime_compare_instant(Self::AsFFI(this), Self::AsFFI(other));
        result
    }

    #[inline]
    pub unsafe fn equals_with_provider(
        this: *const Self,
        other: *const Self,
        p: *const Provider,
    ) -> result_bool_TemporalError {
        let mut result =
            temporal_rs_ZonedDateTime_equals_with_provider(Self::AsFFI(this), Self::AsFFI(other), Provider::AsFFI(p));
        if result.is_ok {
            result_bool_TemporalError::diplomat_new_T_e50bb(Ok_::<bool>::new_154(*result.ok()))
        } else {
            result_bool_TemporalError::diplomat_new_Err__TemporalError_ref_48ed9(
                &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(result.err)),
            )
        }
    }

    #[inline]
    pub unsafe fn offset(ret: *mut result_string_TemporalError, this: *const Self) {
        rt::local!(output, basic_string<i8>);
        <basic_string<i8>>::ctor(output);
        let _output = rt::guard(output);
        let mut write = WriteFromString(output);
        let result = temporal_rs_ZonedDateTime_offset(Self::AsFFI(this), &raw mut write);
        {
            rt::temp!(t_1, Ok_<basic_string<i8>>);
            if result.is_ok {
                Ok_::<basic_string<i8>>::ctor(t_1.p(), output);
                result_string_TemporalError::ctor(ret, t_1.live());
            } else {
                *ret = result_string_TemporalError::diplomat_new_Err__TemporalError_ref_b56be(&mut Err_::<
                    temporal_rs_TemporalError,
                >::new(
                    &mut temporal_rs_TemporalError::FromFFI(result.err),
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn start_of_day_with_provider(
        ret: *mut result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>,
        this: *const Self,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_ZonedDateTime_start_of_day_with_provider(Self::AsFFI(this), Provider::AsFFI(p));
        *ret = {
            if result.is_ok {
                <result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_ZonedDateTime>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_ZonedDateTime::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn get_time_zone_transition_with_provider(
        ret: *mut result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>,
        this: *const Self,
        direction: temporal_rs_TransitionDirection,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_ZonedDateTime_get_time_zone_transition_with_provider(
            Self::AsFFI(this),
            direction.AsFFI(),
            Provider::AsFFI(p),
        );
        *ret = {
            if result.is_ok {
                <result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_ZonedDateTime>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_ZonedDateTime::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn hours_in_day_with_provider(this: *const Self, p: *const Provider) -> result_f64_TemporalError {
        let mut result = temporal_rs_ZonedDateTime_hours_in_day_with_provider(Self::AsFFI(this), Provider::AsFFI(p));
        if result.is_ok {
            result_f64_TemporalError::diplomat_new_T_863f9(Ok_::<f64>::new_154(*result.ok()))
        } else {
            result_f64_TemporalError::diplomat_new_Err__TemporalError_ref_96df9(
                &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
            )
        }
    }

    #[inline]
    pub unsafe fn to_plain_datetime(this: *const Self) -> unique_ptr_PlainDateTime {
        let result = temporal_rs_ZonedDateTime_to_plain_datetime(Self::AsFFI(this));
        unique_ptr_PlainDateTime::new_165(PlainDateTime::FromFFI(result))
    }

    #[inline]
    pub unsafe fn to_plain_date(this: *const Self) -> unique_ptr_PlainDate {
        let result = temporal_rs_ZonedDateTime_to_plain_date(Self::AsFFI(this));
        unique_ptr_PlainDate::new_165(PlainDate::FromFFI(result))
    }

    #[inline]
    pub unsafe fn to_plain_time(this: *const Self) -> unique_ptr_PlainTime {
        let result = temporal_rs_ZonedDateTime_to_plain_time(Self::AsFFI(this));
        unique_ptr_PlainTime::new_165(PlainTime::FromFFI(result))
    }

    #[inline]
    pub unsafe fn to_ixdtf_string_with_provider(
        ret: *mut result_string_TemporalError,
        this: *const Self,
        display_offset: temporal_rs_DisplayOffset,
        display_timezone: temporal_rs_DisplayTimeZone,
        display_calendar: temporal_rs_DisplayCalendar,
        options: temporal_rs_ToStringRoundingOptions,
        p: *const Provider,
    ) {
        rt::local!(output, basic_string<i8>);
        <basic_string<i8>>::ctor(output);
        let _output = rt::guard(output);
        let mut write = WriteFromString(output);
        let result = temporal_rs_ZonedDateTime_to_ixdtf_string_with_provider(
            Self::AsFFI(this),
            display_offset.AsFFI(),
            display_timezone.AsFFI(),
            display_calendar.AsFFI(),
            temporal_rs_ToStringRoundingOptions::AsFFI(&raw const options),
            Provider::AsFFI(p),
            &raw mut write,
        );
        {
            rt::temp!(t_1, Ok_<basic_string<i8>>);
            if result.is_ok {
                Ok_::<basic_string<i8>>::ctor(t_1.p(), output);
                result_string_TemporalError::ctor(ret, t_1.live());
            } else {
                *ret = result_string_TemporalError::diplomat_new_Err__TemporalError_ref_b56be(&mut Err_::<
                    temporal_rs_TemporalError,
                >::new(
                    &mut temporal_rs_TemporalError::FromFFI(result.err),
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn with_calendar(this: *const Self, calendar: temporal_rs_AnyCalendarKind) -> unique_ptr_ZonedDateTime {
        let result = temporal_rs_ZonedDateTime_with_calendar(Self::AsFFI(this), calendar.AsFFI());
        unique_ptr_ZonedDateTime::new_165(Self::FromFFI(result))
    }

    #[inline]
    pub unsafe fn with_plain_time_and_provider(
        ret: *mut result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>,
        this: *const Self,
        time: *const PlainTime,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_ZonedDateTime_with_plain_time_and_provider(
            Self::AsFFI(this),
            if !time.is_null() { PlainTime::AsFFI(time) } else { std::ptr::null::<crate::opaque::PlainTime>() },
            Provider::AsFFI(p),
        );
        *ret = {
            if result.is_ok {
                <result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_ZonedDateTime>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_ZonedDateTime::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn add_with_provider(
        ret: *mut result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>,
        this: *const Self,
        duration: *const Duration,
        mut overflow: __Cr_optional_15d95<temporal_rs_ArithmeticOverflow>,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_ZonedDateTime_add_with_provider(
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
            Provider::AsFFI(p),
        );
        *ret = {
            if result.is_ok {
                <result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_ZonedDateTime>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_ZonedDateTime::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn subtract_with_provider(
        ret: *mut result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>,
        this: *const Self,
        duration: *const Duration,
        mut overflow: __Cr_optional_15d95<temporal_rs_ArithmeticOverflow>,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_ZonedDateTime_subtract_with_provider(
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
            Provider::AsFFI(p),
        );
        *ret = {
            if result.is_ok {
                <result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_ZonedDateTime>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_ZonedDateTime::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn until_with_provider(
        ret: *mut result<unique_ptr_Duration, temporal_rs_TemporalError>,
        this: *const Self,
        other: *const Self,
        settings: temporal_rs_DifferenceSettings,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_ZonedDateTime_until_with_provider(
            Self::AsFFI(this),
            Self::AsFFI(other),
            temporal_rs_DifferenceSettings::AsFFI(&raw const settings),
            Provider::AsFFI(p),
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
    pub unsafe fn since_with_provider(
        ret: *mut result<unique_ptr_Duration, temporal_rs_TemporalError>,
        this: *const Self,
        other: *const Self,
        settings: temporal_rs_DifferenceSettings,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_ZonedDateTime_since_with_provider(
            Self::AsFFI(this),
            Self::AsFFI(other),
            temporal_rs_DifferenceSettings::AsFFI(&raw const settings),
            Provider::AsFFI(p),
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
    pub unsafe fn round_with_provider(
        ret: *mut result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>,
        this: *const Self,
        options: temporal_rs_RoundingOptions,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_ZonedDateTime_round_with_provider(
            Self::AsFFI(this),
            temporal_rs_RoundingOptions::AsFFI(&raw const options),
            Provider::AsFFI(p),
        );
        *ret = {
            if result.is_ok {
                <result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_ZonedDateTime>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_ZonedDateTime::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn hour(this: *const Self) -> u8 {
        let result = temporal_rs_ZonedDateTime_hour(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn minute(this: *const Self) -> u8 {
        let result = temporal_rs_ZonedDateTime_minute(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn second(this: *const Self) -> u8 {
        let result = temporal_rs_ZonedDateTime_second(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn millisecond(this: *const Self) -> u16 {
        let result = temporal_rs_ZonedDateTime_millisecond(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn microsecond(this: *const Self) -> u16 {
        let result = temporal_rs_ZonedDateTime_microsecond(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn nanosecond(this: *const Self) -> u16 {
        let result = temporal_rs_ZonedDateTime_nanosecond(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn calendar(this: *const Self) -> *const Calendar {
        let result = temporal_rs_ZonedDateTime_calendar(Self::AsFFI(this));
        Calendar::FromFFI(result)
    }

    #[inline]
    pub unsafe fn year(this: *const Self) -> i32 {
        let result = temporal_rs_ZonedDateTime_year(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn month(this: *const Self) -> u8 {
        let result = temporal_rs_ZonedDateTime_month(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn month_code(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::ctor(ret);
        let _output = rt::guard(ret);
        let mut write = WriteFromString(ret);
        temporal_rs_ZonedDateTime_month_code(Self::AsFFI(this), &raw mut write);
        core::mem::forget(_output);
    }

    #[inline]
    pub unsafe fn day(this: *const Self) -> u8 {
        let result = temporal_rs_ZonedDateTime_day(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn day_of_week(this: *const Self) -> u16 {
        let result = temporal_rs_ZonedDateTime_day_of_week(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn day_of_year(this: *const Self) -> u16 {
        let result = temporal_rs_ZonedDateTime_day_of_year(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn week_of_year(this: *const Self) -> __Cr_optional_15d95<u8> {
        let result: temporal_rs_ZonedDateTime_week_of_year_result =
            rt::same_bytes(temporal_rs_ZonedDateTime_week_of_year(Self::AsFFI(this)));
        if result.is_ok {
            __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(result.ok)
        } else {
            __Cr_optional_15d95::<u8>::__Cr_new_nullopt_t_f03a1(nullopt)
        }
    }

    #[inline]
    pub unsafe fn year_of_week(this: *const Self) -> __Cr_optional_15d95<i32> {
        let result: temporal_rs_ZonedDateTime_year_of_week_result =
            rt::same_bytes(temporal_rs_ZonedDateTime_year_of_week(Self::AsFFI(this)));
        if result.is_ok {
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(result.ok)
        } else {
            __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt)
        }
    }

    #[inline]
    pub unsafe fn days_in_week(this: *const Self) -> u16 {
        let result = temporal_rs_ZonedDateTime_days_in_week(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn days_in_month(this: *const Self) -> u16 {
        let result = temporal_rs_ZonedDateTime_days_in_month(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn days_in_year(this: *const Self) -> u16 {
        let result = temporal_rs_ZonedDateTime_days_in_year(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn months_in_year(this: *const Self) -> u16 {
        let result = temporal_rs_ZonedDateTime_months_in_year(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn in_leap_year(this: *const Self) -> bool {
        let result = temporal_rs_ZonedDateTime_in_leap_year(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn era(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::ctor(ret);
        let _output = rt::guard(ret);
        let mut write = WriteFromString(ret);
        temporal_rs_ZonedDateTime_era(Self::AsFFI(this), &raw mut write);
        core::mem::forget(_output);
    }

    #[inline]
    pub unsafe fn era_year(this: *const Self) -> __Cr_optional_15d95<i32> {
        let result: temporal_rs_ZonedDateTime_era_year_result =
            rt::same_bytes(temporal_rs_ZonedDateTime_era_year(Self::AsFFI(this)));
        if result.is_ok {
            __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(result.ok)
        } else {
            __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt)
        }
    }

    #[inline]
    pub unsafe fn clone(this: *const Self) -> unique_ptr_ZonedDateTime {
        let result = temporal_rs_ZonedDateTime_clone(Self::AsFFI(this));
        unique_ptr_ZonedDateTime::new_165(Self::FromFFI(result))
    }

    #[inline]
    pub unsafe fn AsFFI(this: *const Self) -> *const crate::opaque::ZonedDateTime {
        this as *const crate::opaque::ZonedDateTime
    }

    #[inline]
    pub unsafe fn FromFFI(ptr: *mut crate::opaque::ZonedDateTime) -> *mut Self { ptr as *mut Self }

    #[inline]
    pub unsafe fn op_delete(ptr: *mut rt::c_void) {
        temporal_rs_ZonedDateTime_destroy(ptr as *mut crate::opaque::ZonedDateTime);
    }
}
