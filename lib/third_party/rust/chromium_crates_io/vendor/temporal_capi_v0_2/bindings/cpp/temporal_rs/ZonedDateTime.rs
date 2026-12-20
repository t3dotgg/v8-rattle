// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ZonedDateTime.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ZonedDateTime.hpp

use crate::opaque;
use crate::imports::{
    temporal_rs_zoned_date_time_add_with_provider, temporal_rs_zoned_date_time_calendar,
    temporal_rs_zoned_date_time_clone, temporal_rs_zoned_date_time_compare_instant, temporal_rs_zoned_date_time_day,
    temporal_rs_zoned_date_time_day_of_week, temporal_rs_zoned_date_time_day_of_year,
    temporal_rs_zoned_date_time_days_in_month, temporal_rs_zoned_date_time_days_in_week,
    temporal_rs_zoned_date_time_days_in_year, temporal_rs_zoned_date_time_destroy,
    temporal_rs_zoned_date_time_epoch_milliseconds, temporal_rs_zoned_date_time_epoch_nanoseconds,
    temporal_rs_zoned_date_time_equals_with_provider, temporal_rs_zoned_date_time_era,
    temporal_rs_zoned_date_time_era_year, temporal_rs_zoned_date_time_from_parsed_with_provider,
    temporal_rs_zoned_date_time_from_partial_with_provider,
    temporal_rs_zoned_date_time_get_time_zone_transition_with_provider, temporal_rs_zoned_date_time_hour,
    temporal_rs_zoned_date_time_hours_in_day_with_provider, temporal_rs_zoned_date_time_in_leap_year,
    temporal_rs_zoned_date_time_microsecond, temporal_rs_zoned_date_time_millisecond,
    temporal_rs_zoned_date_time_minute, temporal_rs_zoned_date_time_month, temporal_rs_zoned_date_time_month_code,
    temporal_rs_zoned_date_time_months_in_year, temporal_rs_zoned_date_time_nanosecond,
    temporal_rs_zoned_date_time_offset, temporal_rs_zoned_date_time_offset_nanoseconds,
    temporal_rs_zoned_date_time_round_with_provider, temporal_rs_zoned_date_time_second,
    temporal_rs_zoned_date_time_since_with_provider, temporal_rs_zoned_date_time_start_of_day_with_provider,
    temporal_rs_zoned_date_time_subtract_with_provider, temporal_rs_zoned_date_time_timezone,
    temporal_rs_zoned_date_time_to_instant, temporal_rs_zoned_date_time_to_ixdtf_string_with_provider,
    temporal_rs_zoned_date_time_to_plain_date, temporal_rs_zoned_date_time_to_plain_datetime,
    temporal_rs_zoned_date_time_to_plain_time, temporal_rs_zoned_date_time_try_new_with_provider,
    temporal_rs_zoned_date_time_until_with_provider, temporal_rs_zoned_date_time_week_of_year,
    temporal_rs_zoned_date_time_with_calendar, temporal_rs_zoned_date_time_with_plain_time_and_provider,
    temporal_rs_zoned_date_time_with_timezone_with_provider, temporal_rs_zoned_date_time_with_with_provider,
    temporal_rs_zoned_date_time_year, temporal_rs_zoned_date_time_year_of_week,
};
use crate::lib::memory::{
    UniquePtrDuration, UniquePtrInstant, UniquePtrPlainDate, UniquePtrPlainDateTime, UniquePtrPlainTime,
    UniquePtrZonedDateTime,
};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::string::basic_string;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::AnyCalendarKind::AnyCalendarKind;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ArithmeticOverflow::{ArithmeticOverflow,
ArithmeticOverflowOption};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Calendar::Calendar;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DifferenceSettings::DifferenceSettings;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Disambiguation::{Disambiguation,
DisambiguationOption};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayCalendar::DisplayCalendar;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayOffset::DisplayOffset;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayTimeZone::DisplayTimeZone;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::I128Nanoseconds::I128Nanoseconds;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Instant::Instant;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OffsetDisambiguation::{OffsetDisambiguation,
OffsetDisambiguationOption};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedZonedDateTime::ParsedZonedDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialZonedDateTime::PartialZonedDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::{
    Day, Month, PlainDate, Year,
};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::{Hour,
Microsecond, Millisecond, Minute, Nanosecond, PlainDateTime, Second};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainTime::PlainTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingOptions::RoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{CapiTemporalError,
TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::TimeZone;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ToStringRoundingOptions::ToStringRoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TransitionDirection::TransitionDirection;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{Err,
Ok, ResultBool, ResultF64, ResultString, result, write_from_string};
use crate::src::objects::string_forwarding_table::OperatorDelete;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZonedDateTime {
    pub _empty: u8,
}

impl ZonedDateTime {
    pub unsafe fn to_ixdtf_string_with_provider_plain(
        p0: *mut ResultString,
        p1: *const Self,
        p2: u32,
        p3: u32,
        p4: u32,
        p5: ToStringRoundingOptions,
        p6: *const Provider,
    ) {
        Self::to_ixdtf_string_with_provider(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4), p5, p6)
    }

    pub unsafe fn add_with_provider_plain(
        p0: *mut result<UniquePtrZonedDateTime, TemporalError>,
        p1: *const Self,
        p2: *const Duration,
        p3: usize,
        p4: *const Provider,
    ) {
        Self::add_with_provider(p0, p1, p2, rt::same_bytes(p3), p4)
    }

    pub unsafe fn subtract_with_provider_plain(
        p0: *mut result<UniquePtrZonedDateTime, TemporalError>,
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
pub struct TemporalRsZonedDateTimeTryNewWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsZonedDateTimeTryNewWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::ZonedDateTime {
        &raw const self.bytes as *mut *mut opaque::ZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeFromPartialWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsZonedDateTimeFromPartialWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::ZonedDateTime {
        &raw const self.bytes as *mut *mut opaque::ZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeFromParsedWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsZonedDateTimeFromParsedWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::ZonedDateTime {
        &raw const self.bytes as *mut *mut opaque::ZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeWithWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsZonedDateTimeWithWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::ZonedDateTime {
        &raw const self.bytes as *mut *mut opaque::ZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeWithTimezoneWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsZonedDateTimeWithTimezoneWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::ZonedDateTime {
        &raw const self.bytes as *mut *mut opaque::ZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeEqualsWithProviderResult {
    pub err: CapiTemporalError,
    pub is_ok: bool,
}

impl TemporalRsZonedDateTimeEqualsWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut bool { &raw const self.err as *mut bool }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeOffsetResult {
    pub err: CapiTemporalError,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeStartOfDayWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsZonedDateTimeStartOfDayWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::ZonedDateTime {
        &raw const self.bytes as *mut *mut opaque::ZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeGetTimeZoneTransitionWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsZonedDateTimeGetTimeZoneTransitionWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::ZonedDateTime {
        &raw const self.bytes as *mut *mut opaque::ZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeHoursInDayWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsZonedDateTimeHoursInDayWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut f64 { &raw const self.bytes as *mut f64 }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeToIxdtfStringWithProviderResult {
    pub err: CapiTemporalError,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeWithPlainTimeAndProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsZonedDateTimeWithPlainTimeAndProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::ZonedDateTime {
        &raw const self.bytes as *mut *mut opaque::ZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeAddWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsZonedDateTimeAddWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::ZonedDateTime {
        &raw const self.bytes as *mut *mut opaque::ZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeSubtractWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsZonedDateTimeSubtractWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::ZonedDateTime {
        &raw const self.bytes as *mut *mut opaque::ZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeUntilWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsZonedDateTimeUntilWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::Duration { &raw const self.bytes as *mut *mut opaque::Duration }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeSinceWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsZonedDateTimeSinceWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::Duration { &raw const self.bytes as *mut *mut opaque::Duration }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeRoundWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsZonedDateTimeRoundWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::ZonedDateTime {
        &raw const self.bytes as *mut *mut opaque::ZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeWeekOfYearResult {
    pub ok: u8,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeYearOfWeekResult {
    pub ok: i32,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeEraYearResult {
    pub ok: i32,
    pub is_ok: bool,
}

impl ZonedDateTime {
    #[inline]
    pub unsafe fn try_new_with_provider(
        ret: *mut result<UniquePtrZonedDateTime, TemporalError>,
        nanosecond: I128Nanoseconds,
        calendar: AnyCalendarKind,
        time_zone: TimeZone,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_zoned_date_time_try_new_with_provider(
            nanosecond.as_ffi(),
            calendar.as_ffi(),
            TimeZone::as_ffi(&raw const time_zone),
            Provider::as_ffi(p),
        );
        *ret = {
            if result.is_ok {
                <result<UniquePtrZonedDateTime, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrZonedDateTime>::new(
                        &mut rt::scoped(UniquePtrZonedDateTime::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrZonedDateTime, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn from_partial_with_provider(
        ret: *mut result<UniquePtrZonedDateTime, TemporalError>,
        partial: PartialZonedDateTime,
        mut overflow: optional<ArithmeticOverflow>,
        mut disambiguation: optional<Disambiguation>,
        mut offset_option: optional<OffsetDisambiguation>,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_zoned_date_time_from_partial_with_provider(
            PartialZonedDateTime::as_ffi(&raw const partial),
            rt::same_bytes::<ArithmeticOverflowOption, usize>(if overflow.base.base.base.base.base.has_value() {
                ArithmeticOverflowOption {
                    ok: (*optional::<ArithmeticOverflow>::value_mut(&raw mut overflow)).as_ffi(),
                    is_ok: true,
                }
            } else {
                ArithmeticOverflowOption { ok: 0, is_ok: false }
            }),
            rt::same_bytes::<DisambiguationOption, usize>(if disambiguation.base.base.base.base.base.has_value() {
                DisambiguationOption {
                    ok: (*optional::<Disambiguation>::value_mut(&raw mut disambiguation)).as_ffi(),
                    is_ok: true,
                }
            } else {
                DisambiguationOption { ok: 0, is_ok: false }
            }),
            rt::same_bytes::<OffsetDisambiguationOption, usize>(
                if offset_option.base.base.base.base.base.has_value() {
                    OffsetDisambiguationOption {
                        ok: (*optional::<OffsetDisambiguation>::value_mut(&raw mut offset_option)).as_ffi(),
                        is_ok: true,
                    }
                } else {
                    OffsetDisambiguationOption { ok: 0, is_ok: false }
                },
            ),
            Provider::as_ffi(p),
        );
        *ret = {
            if result.is_ok {
                <result<UniquePtrZonedDateTime, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrZonedDateTime>::new(
                        &mut rt::scoped(UniquePtrZonedDateTime::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrZonedDateTime, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn from_parsed_with_provider(
        ret: *mut result<UniquePtrZonedDateTime, TemporalError>,
        parsed: *const ParsedZonedDateTime,
        disambiguation: Disambiguation,
        offset_option: OffsetDisambiguation,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_zoned_date_time_from_parsed_with_provider(
            ParsedZonedDateTime::as_ffi(parsed),
            disambiguation.as_ffi(),
            offset_option.as_ffi(),
            Provider::as_ffi(p),
        );
        *ret = {
            if result.is_ok {
                <result<UniquePtrZonedDateTime, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrZonedDateTime>::new(
                        &mut rt::scoped(UniquePtrZonedDateTime::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrZonedDateTime, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn epoch_milliseconds(this: *const Self) -> isize {
        let result = temporal_rs_zoned_date_time_epoch_milliseconds(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn epoch_nanoseconds(this: *const Self) -> I128Nanoseconds {
        let result = temporal_rs_zoned_date_time_epoch_nanoseconds(Self::as_ffi(this));
        I128Nanoseconds::from_ffi(result)
    }

    #[inline]
    pub unsafe fn offset_nanoseconds(this: *const Self) -> isize {
        let result = temporal_rs_zoned_date_time_offset_nanoseconds(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn to_instant(this: *const Self) -> UniquePtrInstant {
        let result = temporal_rs_zoned_date_time_to_instant(Self::as_ffi(this));
        UniquePtrInstant::with_p(Instant::from_ffi(result))
    }

    #[inline]
    pub unsafe fn with_with_provider(
        ret: *mut result<UniquePtrZonedDateTime, TemporalError>,
        this: *const Self,
        partial: PartialZonedDateTime,
        mut disambiguation: optional<Disambiguation>,
        mut offset_option: optional<OffsetDisambiguation>,
        mut overflow: optional<ArithmeticOverflow>,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_zoned_date_time_with_with_provider(
            Self::as_ffi(this),
            PartialZonedDateTime::as_ffi(&raw const partial),
            rt::same_bytes::<DisambiguationOption, usize>(if disambiguation.base.base.base.base.base.has_value() {
                DisambiguationOption {
                    ok: (*optional::<Disambiguation>::value_mut(&raw mut disambiguation)).as_ffi(),
                    is_ok: true,
                }
            } else {
                DisambiguationOption { ok: 0, is_ok: false }
            }),
            rt::same_bytes::<OffsetDisambiguationOption, usize>(
                if offset_option.base.base.base.base.base.has_value() {
                    OffsetDisambiguationOption {
                        ok: (*optional::<OffsetDisambiguation>::value_mut(&raw mut offset_option)).as_ffi(),
                        is_ok: true,
                    }
                } else {
                    OffsetDisambiguationOption { ok: 0, is_ok: false }
                },
            ),
            rt::same_bytes::<ArithmeticOverflowOption, usize>(if overflow.base.base.base.base.base.has_value() {
                ArithmeticOverflowOption {
                    ok: (*optional::<ArithmeticOverflow>::value_mut(&raw mut overflow)).as_ffi(),
                    is_ok: true,
                }
            } else {
                ArithmeticOverflowOption { ok: 0, is_ok: false }
            }),
            Provider::as_ffi(p),
        );
        *ret = {
            if result.is_ok {
                <result<UniquePtrZonedDateTime, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrZonedDateTime>::new(
                        &mut rt::scoped(UniquePtrZonedDateTime::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrZonedDateTime, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn with_timezone_with_provider(
        ret: *mut result<UniquePtrZonedDateTime, TemporalError>,
        this: *const Self,
        zone: TimeZone,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_zoned_date_time_with_timezone_with_provider(
            Self::as_ffi(this),
            TimeZone::as_ffi(&raw const zone),
            Provider::as_ffi(p),
        );
        *ret = {
            if result.is_ok {
                <result<UniquePtrZonedDateTime, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrZonedDateTime>::new(
                        &mut rt::scoped(UniquePtrZonedDateTime::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrZonedDateTime, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn timezone(this: *const Self) -> TimeZone {
        let result = temporal_rs_zoned_date_time_timezone(Self::as_ffi(this));
        TimeZone::from_ffi(result)
    }

    #[inline]
    pub unsafe fn compare_instant(this: *const Self, other: *const Self) -> i8 {
        let result = temporal_rs_zoned_date_time_compare_instant(Self::as_ffi(this), Self::as_ffi(other));
        result
    }

    #[inline]
    pub unsafe fn equals_with_provider(this: *const Self, other: *const Self, p: *const Provider) -> ResultBool {
        let mut result = temporal_rs_zoned_date_time_equals_with_provider(
            Self::as_ffi(this),
            Self::as_ffi(other),
            Provider::as_ffi(p),
        );
        if result.is_ok {
            ResultBool::from_ok_move(Ok::<bool>::from_i(*result.ok()))
        } else {
            ResultBool::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(result.err)))
        }
    }

    #[inline]
    pub unsafe fn offset(ret: *mut ResultString, this: *const Self) {
        rt::object!(basic_string<i8>, output = <basic_string<i8>>::construct());
        let mut write = write_from_string(output);
        let result = temporal_rs_zoned_date_time_offset(Self::as_ffi(this), &raw mut write);
        {
            rt::temp!(t, Ok<basic_string<i8>>);
            if result.is_ok {
                Ok::<basic_string<i8>>::construct(t.p(), output);
                ResultString::construct(ret, t.live());
            } else {
                *ret = ResultString::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(result.err)));
            }
        }
    }

    #[inline]
    pub unsafe fn start_of_day_with_provider(
        ret: *mut result<UniquePtrZonedDateTime, TemporalError>,
        this: *const Self,
        p: *const Provider,
    ) {
        let mut result =
            temporal_rs_zoned_date_time_start_of_day_with_provider(Self::as_ffi(this), Provider::as_ffi(p));
        *ret = {
            if result.is_ok {
                <result<UniquePtrZonedDateTime, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrZonedDateTime>::new(
                        &mut rt::scoped(UniquePtrZonedDateTime::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrZonedDateTime, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn get_time_zone_transition_with_provider(
        ret: *mut result<UniquePtrZonedDateTime, TemporalError>,
        this: *const Self,
        direction: TransitionDirection,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_zoned_date_time_get_time_zone_transition_with_provider(
            Self::as_ffi(this),
            direction.as_ffi(),
            Provider::as_ffi(p),
        );
        *ret = {
            if result.is_ok {
                <result<UniquePtrZonedDateTime, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrZonedDateTime>::new(
                        &mut rt::scoped(UniquePtrZonedDateTime::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrZonedDateTime, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn hours_in_day_with_provider(this: *const Self, p: *const Provider) -> ResultF64 {
        let mut result =
            temporal_rs_zoned_date_time_hours_in_day_with_provider(Self::as_ffi(this), Provider::as_ffi(p));
        if result.is_ok {
            ResultF64::from_ok_move(Ok::<f64>::from_i(*result.ok()))
        } else {
            ResultF64::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(*result.err())))
        }
    }

    #[inline]
    pub unsafe fn to_plain_datetime(this: *const Self) -> UniquePtrPlainDateTime {
        let result = temporal_rs_zoned_date_time_to_plain_datetime(Self::as_ffi(this));
        UniquePtrPlainDateTime::with_p(PlainDateTime::from_ffi(result))
    }

    #[inline]
    pub unsafe fn to_plain_date(this: *const Self) -> UniquePtrPlainDate {
        let result = temporal_rs_zoned_date_time_to_plain_date(Self::as_ffi(this));
        UniquePtrPlainDate::with_p(PlainDate::from_ffi(result))
    }

    #[inline]
    pub unsafe fn to_plain_time(this: *const Self) -> UniquePtrPlainTime {
        let result = temporal_rs_zoned_date_time_to_plain_time(Self::as_ffi(this));
        UniquePtrPlainTime::with_p(PlainTime::from_ffi(result))
    }

    #[inline]
    pub unsafe fn to_ixdtf_string_with_provider(
        ret: *mut ResultString,
        this: *const Self,
        display_offset: DisplayOffset,
        display_timezone: DisplayTimeZone,
        display_calendar: DisplayCalendar,
        options: ToStringRoundingOptions,
        p: *const Provider,
    ) {
        rt::object!(basic_string<i8>, output = <basic_string<i8>>::construct());
        let mut write = write_from_string(output);
        let result = temporal_rs_zoned_date_time_to_ixdtf_string_with_provider(
            Self::as_ffi(this),
            display_offset.as_ffi(),
            display_timezone.as_ffi(),
            display_calendar.as_ffi(),
            ToStringRoundingOptions::as_ffi(&raw const options),
            Provider::as_ffi(p),
            &raw mut write,
        );
        {
            rt::temp!(t, Ok<basic_string<i8>>);
            if result.is_ok {
                Ok::<basic_string<i8>>::construct(t.p(), output);
                ResultString::construct(ret, t.live());
            } else {
                *ret = ResultString::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(result.err)));
            }
        }
    }

    #[inline]
    pub unsafe fn with_calendar(this: *const Self, calendar: AnyCalendarKind) -> UniquePtrZonedDateTime {
        let result = temporal_rs_zoned_date_time_with_calendar(Self::as_ffi(this), calendar.as_ffi());
        UniquePtrZonedDateTime::with_p(Self::from_ffi(result))
    }

    #[inline]
    pub unsafe fn with_plain_time_and_provider(
        ret: *mut result<UniquePtrZonedDateTime, TemporalError>,
        this: *const Self,
        time: *const PlainTime,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_zoned_date_time_with_plain_time_and_provider(
            Self::as_ffi(this),
            if !time.is_null() { PlainTime::as_ffi(time) } else { std::ptr::null::<opaque::PlainTime>() },
            Provider::as_ffi(p),
        );
        *ret = {
            if result.is_ok {
                <result<UniquePtrZonedDateTime, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrZonedDateTime>::new(
                        &mut rt::scoped(UniquePtrZonedDateTime::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrZonedDateTime, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn add_with_provider(
        ret: *mut result<UniquePtrZonedDateTime, TemporalError>,
        this: *const Self,
        duration: *const Duration,
        mut overflow: optional<ArithmeticOverflow>,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_zoned_date_time_add_with_provider(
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
            Provider::as_ffi(p),
        );
        *ret = {
            if result.is_ok {
                <result<UniquePtrZonedDateTime, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrZonedDateTime>::new(
                        &mut rt::scoped(UniquePtrZonedDateTime::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrZonedDateTime, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn subtract_with_provider(
        ret: *mut result<UniquePtrZonedDateTime, TemporalError>,
        this: *const Self,
        duration: *const Duration,
        mut overflow: optional<ArithmeticOverflow>,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_zoned_date_time_subtract_with_provider(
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
            Provider::as_ffi(p),
        );
        *ret = {
            if result.is_ok {
                <result<UniquePtrZonedDateTime, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrZonedDateTime>::new(
                        &mut rt::scoped(UniquePtrZonedDateTime::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrZonedDateTime, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn until_with_provider(
        ret: *mut result<UniquePtrDuration, TemporalError>,
        this: *const Self,
        other: *const Self,
        settings: DifferenceSettings,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_zoned_date_time_until_with_provider(
            Self::as_ffi(this),
            Self::as_ffi(other),
            DifferenceSettings::as_ffi(&raw const settings),
            Provider::as_ffi(p),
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
    pub unsafe fn since_with_provider(
        ret: *mut result<UniquePtrDuration, TemporalError>,
        this: *const Self,
        other: *const Self,
        settings: DifferenceSettings,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_zoned_date_time_since_with_provider(
            Self::as_ffi(this),
            Self::as_ffi(other),
            DifferenceSettings::as_ffi(&raw const settings),
            Provider::as_ffi(p),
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
    pub unsafe fn round_with_provider(
        ret: *mut result<UniquePtrZonedDateTime, TemporalError>,
        this: *const Self,
        options: RoundingOptions,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_zoned_date_time_round_with_provider(
            Self::as_ffi(this),
            RoundingOptions::as_ffi(&raw const options),
            Provider::as_ffi(p),
        );
        *ret = {
            if result.is_ok {
                <result<UniquePtrZonedDateTime, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrZonedDateTime>::new(
                        &mut rt::scoped(UniquePtrZonedDateTime::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrZonedDateTime, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn hour(this: *const Self) -> u8 {
        let result = temporal_rs_zoned_date_time_hour(Self::as_ffi(this));
        result
    }
}

impl Hour for ZonedDateTime {
    #[inline(always)]
    unsafe fn hour(this: *const Self) -> u8 { ZonedDateTime::hour(this) }
}

impl ZonedDateTime {
    #[inline]
    pub unsafe fn minute(this: *const Self) -> u8 {
        let result = temporal_rs_zoned_date_time_minute(Self::as_ffi(this));
        result
    }
}

impl Minute for ZonedDateTime {
    #[inline(always)]
    unsafe fn minute(this: *const Self) -> u8 { ZonedDateTime::minute(this) }
}

impl ZonedDateTime {
    #[inline]
    pub unsafe fn second(this: *const Self) -> u8 {
        let result = temporal_rs_zoned_date_time_second(Self::as_ffi(this));
        result
    }
}

impl Second for ZonedDateTime {
    #[inline(always)]
    unsafe fn second(this: *const Self) -> u8 { ZonedDateTime::second(this) }
}

impl ZonedDateTime {
    #[inline]
    pub unsafe fn millisecond(this: *const Self) -> u16 {
        let result = temporal_rs_zoned_date_time_millisecond(Self::as_ffi(this));
        result
    }
}

impl Millisecond for ZonedDateTime {
    #[inline(always)]
    unsafe fn millisecond(this: *const Self) -> u16 { ZonedDateTime::millisecond(this) }
}

impl ZonedDateTime {
    #[inline]
    pub unsafe fn microsecond(this: *const Self) -> u16 {
        let result = temporal_rs_zoned_date_time_microsecond(Self::as_ffi(this));
        result
    }
}

impl Microsecond for ZonedDateTime {
    #[inline(always)]
    unsafe fn microsecond(this: *const Self) -> u16 { ZonedDateTime::microsecond(this) }
}

impl ZonedDateTime {
    #[inline]
    pub unsafe fn nanosecond(this: *const Self) -> u16 {
        let result = temporal_rs_zoned_date_time_nanosecond(Self::as_ffi(this));
        result
    }
}

impl Nanosecond for ZonedDateTime {
    #[inline(always)]
    unsafe fn nanosecond(this: *const Self) -> u16 { ZonedDateTime::nanosecond(this) }
}

impl ZonedDateTime {
    #[inline]
    pub unsafe fn calendar(this: *const Self) -> *const Calendar {
        let result = temporal_rs_zoned_date_time_calendar(Self::as_ffi(this));
        Calendar::from_ffi(result)
    }
}

impl crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::Calendar for ZonedDateTime {
    #[inline(always)]
    unsafe fn calendar(this: *const Self) -> *const Calendar { ZonedDateTime::calendar(this) }
}

impl ZonedDateTime {
    #[inline]
    pub unsafe fn year(this: *const Self) -> i32 {
        let result = temporal_rs_zoned_date_time_year(Self::as_ffi(this));
        result
    }
}

impl Year for ZonedDateTime {
    #[inline(always)]
    unsafe fn year(this: *const Self) -> i32 { ZonedDateTime::year(this) }
}

impl ZonedDateTime {
    #[inline]
    pub unsafe fn month(this: *const Self) -> u8 {
        let result = temporal_rs_zoned_date_time_month(Self::as_ffi(this));
        result
    }
}

impl Month for ZonedDateTime {
    #[inline(always)]
    unsafe fn month(this: *const Self) -> u8 { ZonedDateTime::month(this) }
}

impl ZonedDateTime {
    #[inline]
    pub unsafe fn month_code(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::construct(ret);
        let _output = rt::guard(ret);
        let mut write = write_from_string(ret);
        temporal_rs_zoned_date_time_month_code(Self::as_ffi(this), &raw mut write);
        core::mem::forget(_output);
    }

    #[inline]
    pub unsafe fn day(this: *const Self) -> u8 {
        let result = temporal_rs_zoned_date_time_day(Self::as_ffi(this));
        result
    }
}

impl Day for ZonedDateTime {
    #[inline(always)]
    unsafe fn day(this: *const Self) -> u8 { ZonedDateTime::day(this) }
}

impl ZonedDateTime {
    #[inline]
    pub unsafe fn day_of_week(this: *const Self) -> u16 {
        let result = temporal_rs_zoned_date_time_day_of_week(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn day_of_year(this: *const Self) -> u16 {
        let result = temporal_rs_zoned_date_time_day_of_year(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn week_of_year(this: *const Self) -> optional<u8> {
        let result: TemporalRsZonedDateTimeWeekOfYearResult =
            rt::same_bytes(temporal_rs_zoned_date_time_week_of_year(Self::as_ffi(this)));
        if result.is_ok {
            optional::<u8>::from_v_ref(result.ok)
        } else {
            optional::<u8>::from_nullopt_t_nullopt_t(NULLOPT)
        }
    }

    #[inline]
    pub unsafe fn year_of_week(this: *const Self) -> optional<i32> {
        let result: TemporalRsZonedDateTimeYearOfWeekResult =
            rt::same_bytes(temporal_rs_zoned_date_time_year_of_week(Self::as_ffi(this)));
        if result.is_ok {
            optional::<i32>::from_v_ref(result.ok)
        } else {
            optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT)
        }
    }

    #[inline]
    pub unsafe fn days_in_week(this: *const Self) -> u16 {
        let result = temporal_rs_zoned_date_time_days_in_week(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn days_in_month(this: *const Self) -> u16 {
        let result = temporal_rs_zoned_date_time_days_in_month(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn days_in_year(this: *const Self) -> u16 {
        let result = temporal_rs_zoned_date_time_days_in_year(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn months_in_year(this: *const Self) -> u16 {
        let result = temporal_rs_zoned_date_time_months_in_year(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn in_leap_year(this: *const Self) -> bool {
        let result = temporal_rs_zoned_date_time_in_leap_year(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn era(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::construct(ret);
        let _output = rt::guard(ret);
        let mut write = write_from_string(ret);
        temporal_rs_zoned_date_time_era(Self::as_ffi(this), &raw mut write);
        core::mem::forget(_output);
    }

    #[inline]
    pub unsafe fn era_year(this: *const Self) -> optional<i32> {
        let result: TemporalRsZonedDateTimeEraYearResult =
            rt::same_bytes(temporal_rs_zoned_date_time_era_year(Self::as_ffi(this)));
        if result.is_ok {
            optional::<i32>::from_v_ref(result.ok)
        } else {
            optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT)
        }
    }

    #[inline]
    pub unsafe fn clone(this: *const Self) -> UniquePtrZonedDateTime {
        let result = temporal_rs_zoned_date_time_clone(Self::as_ffi(this));
        UniquePtrZonedDateTime::with_p(Self::from_ffi(result))
    }

    #[inline]
    pub unsafe fn as_ffi(this: *const Self) -> *const opaque::ZonedDateTime { this as *const opaque::ZonedDateTime }

    #[inline]
    pub unsafe fn from_ffi(ptr: *mut opaque::ZonedDateTime) -> *mut Self { ptr as *mut Self }

    #[inline]
    pub unsafe fn operator_delete(ptr: *mut rt::c_void) {
        temporal_rs_zoned_date_time_destroy(ptr as *mut opaque::ZonedDateTime);
    }
}

impl OperatorDelete for ZonedDateTime {
    #[inline(always)]
    unsafe fn operator_delete(ptr: *mut rt::c_void) { ZonedDateTime::operator_delete(ptr) }
}
