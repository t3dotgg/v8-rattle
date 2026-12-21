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
use crate::lib::memory::{OperatorDelete, default_delete, unique_ptr};
use crate::lib::optional::{NULLOPT, optional_2, optional_3};
use crate::lib::string::string;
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
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::PlainDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainTime::PlainTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingOptions::RoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{CapiTemporalError,
TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::TimeZone;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ToStringRoundingOptions::ToStringRoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TransitionDirection::TransitionDirection;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{Err,
Ok, ResultDuration, ResultZonedDateTime, result, write_from_string};
use crate::lib::variant::{VariantBool, VariantF64, VariantString};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZonedDateTime {
    pub _empty: u8,
}

impl ZonedDateTime {
    pub unsafe fn to_instant_plain(p0: *const Self) -> unique_ptr<Instant, default_delete<Instant>> {
        (*p0).to_instant()
    }

    pub unsafe fn to_plain_datetime_plain(p0: *const Self) -> unique_ptr<PlainDateTime, default_delete<PlainDateTime>> {
        (*p0).to_plain_datetime()
    }

    pub unsafe fn to_plain_date_plain(p0: *const Self) -> unique_ptr<PlainDate, default_delete<PlainDate>> {
        (*p0).to_plain_date()
    }

    pub unsafe fn to_plain_time_plain(p0: *const Self) -> unique_ptr<PlainTime, default_delete<PlainTime>> {
        (*p0).to_plain_time()
    }

    pub unsafe fn to_ixdtf_string_with_provider_plain(
        p0: *mut result<string, TemporalError, VariantString>,
        p1: *const Self,
        p2: u32,
        p3: u32,
        p4: u32,
        p5: ToStringRoundingOptions,
        p6: *const Provider,
    ) {
        (*p1).to_ixdtf_string_with_provider(
            Ptr::new(p0),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
            p5,
            Ptr::new(p6),
        )
    }

    pub unsafe fn add_with_provider_plain(
        p0: *mut ResultZonedDateTime,
        p1: *const Self,
        p2: *const Duration,
        p3: usize,
        p4: *const Provider,
    ) {
        (*p1).add_with_provider(Ptr::new(p0), Ptr::new(p2), rt::same_bytes(p3), Ptr::new(p4))
    }

    pub unsafe fn subtract_with_provider_plain(
        p0: *mut ResultZonedDateTime,
        p1: *const Self,
        p2: *const Duration,
        p3: usize,
        p4: *const Provider,
    ) {
        (*p1).subtract_with_provider(Ptr::new(p0), Ptr::new(p2), rt::same_bytes(p3), Ptr::new(p4))
    }

    pub unsafe fn until_with_provider_plain(
        p0: *mut ResultDuration,
        p1: *const Self,
        p2: *const Self,
        p3: DifferenceSettings,
        p4: *const Provider,
    ) {
        (*p1).until_with_provider(Ptr::new(p0), Ptr::new(p2), p3, Ptr::new(p4))
    }

    pub unsafe fn since_with_provider_plain(
        p0: *mut ResultDuration,
        p1: *const Self,
        p2: *const Self,
        p3: DifferenceSettings,
        p4: *const Provider,
    ) {
        (*p1).since_with_provider(Ptr::new(p0), Ptr::new(p2), p3, Ptr::new(p4))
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
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::ZonedDateTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::ZonedDateTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeFromPartialWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsZonedDateTimeFromPartialWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::ZonedDateTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::ZonedDateTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeFromParsedWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsZonedDateTimeFromParsedWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::ZonedDateTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::ZonedDateTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeWithWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsZonedDateTimeWithWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::ZonedDateTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::ZonedDateTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeWithTimezoneWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsZonedDateTimeWithTimezoneWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::ZonedDateTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::ZonedDateTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeEqualsWithProviderResult {
    pub err: CapiTemporalError,
    pub is_ok: bool,
}

impl TemporalRsZonedDateTimeEqualsWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<bool> { Ptr::new(&raw const self.err as *mut bool) }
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
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::ZonedDateTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::ZonedDateTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeGetTimeZoneTransitionWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsZonedDateTimeGetTimeZoneTransitionWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::ZonedDateTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::ZonedDateTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeHoursInDayWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsZonedDateTimeHoursInDayWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<f64> { Ptr::new(&raw const self.bytes as *mut f64) }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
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
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::ZonedDateTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::ZonedDateTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeAddWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsZonedDateTimeAddWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::ZonedDateTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::ZonedDateTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeSubtractWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsZonedDateTimeSubtractWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::ZonedDateTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::ZonedDateTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeUntilWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsZonedDateTimeUntilWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::Duration>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::Duration>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeSinceWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsZonedDateTimeSinceWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::Duration>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::Duration>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsZonedDateTimeRoundWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsZonedDateTimeRoundWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::ZonedDateTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::ZonedDateTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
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
        ret: Ptr<ResultZonedDateTime>,
        nanosecond: I128Nanoseconds,
        calendar: AnyCalendarKind,
        time_zone: TimeZone,
        p: Ptr<Provider>,
    ) {
        let result: TemporalRsZonedDateTimeTryNewWithProviderResult =
            rt::same_bytes(temporal_rs_zoned_date_time_try_new_with_provider(
                nanosecond.as_ffi(),
                calendar.as_ffi(),
                time_zone.as_ffi(),
                p.as_ffi().raw(),
            ));
        *ret.m() = {
            if result.is_ok {
                ResultZonedDateTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultZonedDateTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn from_partial_with_provider(
        ret: Ptr<ResultZonedDateTime>,
        partial: PartialZonedDateTime,
        overflow: optional_3<ArithmeticOverflow>,
        disambiguation: optional_3<Disambiguation>,
        offset_option: optional_3<OffsetDisambiguation>,
        p: Ptr<Provider>,
    ) {
        let result: TemporalRsZonedDateTimeFromPartialWithProviderResult =
            rt::same_bytes(temporal_rs_zoned_date_time_from_partial_with_provider(
                rt::same_bytes(partial.as_ffi()),
                rt::same_bytes::<ArithmeticOverflowOption, usize>(if overflow.base.has_value() {
                    ArithmeticOverflowOption { ok: overflow.value_mut().as_ffi(), is_ok: true }
                } else {
                    ArithmeticOverflowOption { ok: 0, is_ok: false }
                }),
                rt::same_bytes::<DisambiguationOption, usize>(if disambiguation.base.has_value() {
                    DisambiguationOption { ok: disambiguation.value_mut().as_ffi(), is_ok: true }
                } else {
                    DisambiguationOption { ok: 0, is_ok: false }
                }),
                rt::same_bytes::<OffsetDisambiguationOption, usize>(if offset_option.base.has_value() {
                    OffsetDisambiguationOption { ok: offset_option.value_mut().as_ffi(), is_ok: true }
                } else {
                    OffsetDisambiguationOption { ok: 0, is_ok: false }
                }),
                p.as_ffi().raw(),
            ));
        *ret.m() = {
            if result.is_ok {
                ResultZonedDateTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultZonedDateTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn from_parsed_with_provider(
        ret: Ptr<ResultZonedDateTime>,
        parsed: Ptr<ParsedZonedDateTime>,
        disambiguation: Disambiguation,
        offset_option: OffsetDisambiguation,
        p: Ptr<Provider>,
    ) {
        let result: TemporalRsZonedDateTimeFromParsedWithProviderResult =
            rt::same_bytes(temporal_rs_zoned_date_time_from_parsed_with_provider(
                parsed.as_ffi().raw(),
                disambiguation.as_ffi(),
                offset_option.as_ffi(),
                p.as_ffi().raw(),
            ));
        *ret.m() = {
            if result.is_ok {
                ResultZonedDateTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultZonedDateTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn epoch_milliseconds(&self) -> isize {
        let result = temporal_rs_zoned_date_time_epoch_milliseconds(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn epoch_nanoseconds(&self) -> I128Nanoseconds {
        let result = temporal_rs_zoned_date_time_epoch_nanoseconds(self.as_ffi().raw());
        I128Nanoseconds::from_ffi(result)
    }

    #[inline]
    pub unsafe fn offset_nanoseconds(&self) -> isize {
        let result = temporal_rs_zoned_date_time_offset_nanoseconds(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn to_instant(&self) -> unique_ptr<Instant, default_delete<Instant>> {
        let result = Ptr::new(temporal_rs_zoned_date_time_to_instant(self.as_ffi().raw()));
        unique_ptr::with_ptr(Instant::from_ffi(result))
    }

    #[inline]
    pub unsafe fn with_with_provider(
        &self,
        ret: Ptr<ResultZonedDateTime>,
        partial: PartialZonedDateTime,
        disambiguation: optional_3<Disambiguation>,
        offset_option: optional_3<OffsetDisambiguation>,
        overflow: optional_3<ArithmeticOverflow>,
        p: Ptr<Provider>,
    ) {
        let result: TemporalRsZonedDateTimeWithWithProviderResult =
            rt::same_bytes(temporal_rs_zoned_date_time_with_with_provider(
                self.as_ffi().raw(),
                rt::same_bytes(partial.as_ffi()),
                rt::same_bytes::<DisambiguationOption, usize>(if disambiguation.base.has_value() {
                    DisambiguationOption { ok: disambiguation.value_mut().as_ffi(), is_ok: true }
                } else {
                    DisambiguationOption { ok: 0, is_ok: false }
                }),
                rt::same_bytes::<OffsetDisambiguationOption, usize>(if offset_option.base.has_value() {
                    OffsetDisambiguationOption { ok: offset_option.value_mut().as_ffi(), is_ok: true }
                } else {
                    OffsetDisambiguationOption { ok: 0, is_ok: false }
                }),
                rt::same_bytes::<ArithmeticOverflowOption, usize>(if overflow.base.has_value() {
                    ArithmeticOverflowOption { ok: overflow.value_mut().as_ffi(), is_ok: true }
                } else {
                    ArithmeticOverflowOption { ok: 0, is_ok: false }
                }),
                p.as_ffi().raw(),
            ));
        *ret.m() = {
            if result.is_ok {
                ResultZonedDateTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultZonedDateTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn with_timezone_with_provider(&self, ret: Ptr<ResultZonedDateTime>, zone: TimeZone, p: Ptr<Provider>) {
        let result: TemporalRsZonedDateTimeWithTimezoneWithProviderResult =
            rt::same_bytes(temporal_rs_zoned_date_time_with_timezone_with_provider(
                self.as_ffi().raw(),
                zone.as_ffi(),
                p.as_ffi().raw(),
            ));
        *ret.m() = {
            if result.is_ok {
                ResultZonedDateTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultZonedDateTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn timezone(&self) -> TimeZone {
        let result = temporal_rs_zoned_date_time_timezone(self.as_ffi().raw());
        TimeZone::from_ffi(result)
    }

    #[inline]
    pub unsafe fn compare_instant(&self, other: Ptr<Self>) -> i8 {
        let result = temporal_rs_zoned_date_time_compare_instant(self.as_ffi().raw(), other.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn equals_with_provider(
        &self,
        other: Ptr<Self>,
        p: Ptr<Provider>,
    ) -> result<bool, TemporalError, VariantBool> {
        let result: TemporalRsZonedDateTimeEqualsWithProviderResult =
            rt::same_bytes(temporal_rs_zoned_date_time_equals_with_provider(
                self.as_ffi().raw(),
                other.as_ffi().raw(),
                p.as_ffi().raw(),
            ));
        if result.is_ok {
            result::<bool, TemporalError, VariantBool>::from_ok_move(Ok::from_copy(*result.ok()))
        } else {
            result::<bool, TemporalError, VariantBool>::from_err_2(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                &mut TemporalError::from_ffi(result.err),
            ))))
        }
    }

    #[inline]
    pub unsafe fn offset(&self, ret: Ptr<result<string, TemporalError, VariantString>>) {
        rt::scoped!(string, output = string::new());
        let mut write = write_from_string(output.p());
        let result: TemporalRsZonedDateTimeOffsetResult =
            rt::same_bytes(temporal_rs_zoned_date_time_offset(self.as_ffi().raw(), write.p().raw()));
        *ret.m() = {
            if result.is_ok {
                result::<string, TemporalError, VariantString>::new(Ptr::to(&mut rt::scoped(Ok::new(output.p())).0))
            } else {
                result::<string, TemporalError, VariantString>::from_err(Ptr::to(&mut Err::<TemporalError>::new(
                    Ptr::to(&mut TemporalError::from_ffi(result.err)),
                )))
            }
        };
    }

    #[inline]
    pub unsafe fn start_of_day_with_provider(&self, ret: Ptr<ResultZonedDateTime>, p: Ptr<Provider>) {
        let result: TemporalRsZonedDateTimeStartOfDayWithProviderResult = rt::same_bytes(
            temporal_rs_zoned_date_time_start_of_day_with_provider(self.as_ffi().raw(), p.as_ffi().raw()),
        );
        *ret.m() = {
            if result.is_ok {
                ResultZonedDateTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultZonedDateTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn get_time_zone_transition_with_provider(
        &self,
        ret: Ptr<ResultZonedDateTime>,
        direction: TransitionDirection,
        p: Ptr<Provider>,
    ) {
        let result: TemporalRsZonedDateTimeGetTimeZoneTransitionWithProviderResult =
            rt::same_bytes(temporal_rs_zoned_date_time_get_time_zone_transition_with_provider(
                self.as_ffi().raw(),
                direction.as_ffi(),
                p.as_ffi().raw(),
            ));
        *ret.m() = {
            if result.is_ok {
                ResultZonedDateTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultZonedDateTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn hours_in_day_with_provider(&self, p: Ptr<Provider>) -> result<f64, TemporalError, VariantF64> {
        let result: TemporalRsZonedDateTimeHoursInDayWithProviderResult = rt::same_bytes(
            temporal_rs_zoned_date_time_hours_in_day_with_provider(self.as_ffi().raw(), p.as_ffi().raw()),
        );
        if result.is_ok {
            result::<f64, TemporalError, VariantF64>::from_ok_move(Ok::from_copy(*result.ok()))
        } else {
            result::<f64, TemporalError, VariantF64>::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                &mut TemporalError::from_ffi(*result.err()),
            ))))
        }
    }

    #[inline]
    pub unsafe fn to_plain_datetime(&self) -> unique_ptr<PlainDateTime, default_delete<PlainDateTime>> {
        let result = Ptr::new(temporal_rs_zoned_date_time_to_plain_datetime(self.as_ffi().raw()));
        unique_ptr::with_ptr(PlainDateTime::from_ffi(result))
    }

    #[inline]
    pub unsafe fn to_plain_date(&self) -> unique_ptr<PlainDate, default_delete<PlainDate>> {
        let result = Ptr::new(temporal_rs_zoned_date_time_to_plain_date(self.as_ffi().raw()));
        unique_ptr::with_ptr(PlainDate::from_ffi(result))
    }

    #[inline]
    pub unsafe fn to_plain_time(&self) -> unique_ptr<PlainTime, default_delete<PlainTime>> {
        let result = Ptr::new(temporal_rs_zoned_date_time_to_plain_time(self.as_ffi().raw()));
        unique_ptr::with_ptr(PlainTime::from_ffi(result))
    }

    #[inline]
    pub unsafe fn to_ixdtf_string_with_provider(
        &self,
        ret: Ptr<result<string, TemporalError, VariantString>>,
        display_offset: DisplayOffset,
        display_timezone: DisplayTimeZone,
        display_calendar: DisplayCalendar,
        options: ToStringRoundingOptions,
        p: Ptr<Provider>,
    ) {
        rt::scoped!(string, output = string::new());
        let mut write = write_from_string(output.p());
        let result: TemporalRsZonedDateTimeToIxdtfStringWithProviderResult =
            rt::same_bytes(temporal_rs_zoned_date_time_to_ixdtf_string_with_provider(
                self.as_ffi().raw(),
                display_offset.as_ffi(),
                display_timezone.as_ffi(),
                display_calendar.as_ffi(),
                options.as_ffi(),
                p.as_ffi().raw(),
                write.p().raw(),
            ));
        *ret.m() = {
            if result.is_ok {
                result::<string, TemporalError, VariantString>::new(Ptr::to(&mut rt::scoped(Ok::new(output.p())).0))
            } else {
                result::<string, TemporalError, VariantString>::from_err(Ptr::to(&mut Err::<TemporalError>::new(
                    Ptr::to(&mut TemporalError::from_ffi(result.err)),
                )))
            }
        };
    }

    #[inline]
    pub unsafe fn with_calendar(&self, calendar: AnyCalendarKind) -> unique_ptr<Self, default_delete<Self>> {
        let result = Ptr::new(temporal_rs_zoned_date_time_with_calendar(self.as_ffi().raw(), calendar.as_ffi()));
        unique_ptr::with_ptr(Self::from_ffi(result))
    }

    #[inline]
    pub unsafe fn with_plain_time_and_provider(
        &self,
        ret: Ptr<ResultZonedDateTime>,
        time: Ptr<PlainTime>,
        p: Ptr<Provider>,
    ) {
        let result: TemporalRsZonedDateTimeWithPlainTimeAndProviderResult =
            rt::same_bytes(temporal_rs_zoned_date_time_with_plain_time_and_provider(
                self.as_ffi().raw(),
                (if !time.is_null() { time.as_ffi() } else { Ptr::<opaque::PlainTime>::null() }).raw(),
                p.as_ffi().raw(),
            ));
        *ret.m() = {
            if result.is_ok {
                ResultZonedDateTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultZonedDateTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn add_with_provider(
        &self,
        ret: Ptr<ResultZonedDateTime>,
        duration: Ptr<Duration>,
        overflow: optional_3<ArithmeticOverflow>,
        p: Ptr<Provider>,
    ) {
        let result: TemporalRsZonedDateTimeAddWithProviderResult =
            rt::same_bytes(temporal_rs_zoned_date_time_add_with_provider(
                self.as_ffi().raw(),
                duration.as_ffi().raw(),
                rt::same_bytes::<ArithmeticOverflowOption, usize>(if overflow.base.has_value() {
                    ArithmeticOverflowOption { ok: overflow.value_mut().as_ffi(), is_ok: true }
                } else {
                    ArithmeticOverflowOption { ok: 0, is_ok: false }
                }),
                p.as_ffi().raw(),
            ));
        *ret.m() = {
            if result.is_ok {
                ResultZonedDateTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultZonedDateTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn subtract_with_provider(
        &self,
        ret: Ptr<ResultZonedDateTime>,
        duration: Ptr<Duration>,
        overflow: optional_3<ArithmeticOverflow>,
        p: Ptr<Provider>,
    ) {
        let result: TemporalRsZonedDateTimeSubtractWithProviderResult =
            rt::same_bytes(temporal_rs_zoned_date_time_subtract_with_provider(
                self.as_ffi().raw(),
                duration.as_ffi().raw(),
                rt::same_bytes::<ArithmeticOverflowOption, usize>(if overflow.base.has_value() {
                    ArithmeticOverflowOption { ok: overflow.value_mut().as_ffi(), is_ok: true }
                } else {
                    ArithmeticOverflowOption { ok: 0, is_ok: false }
                }),
                p.as_ffi().raw(),
            ));
        *ret.m() = {
            if result.is_ok {
                ResultZonedDateTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultZonedDateTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn until_with_provider(
        &self,
        ret: Ptr<ResultDuration>,
        other: Ptr<Self>,
        settings: DifferenceSettings,
        p: Ptr<Provider>,
    ) {
        let result: TemporalRsZonedDateTimeUntilWithProviderResult =
            rt::same_bytes(temporal_rs_zoned_date_time_until_with_provider(
                self.as_ffi().raw(),
                other.as_ffi().raw(),
                settings.as_ffi(),
                p.as_ffi().raw(),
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
    pub unsafe fn since_with_provider(
        &self,
        ret: Ptr<ResultDuration>,
        other: Ptr<Self>,
        settings: DifferenceSettings,
        p: Ptr<Provider>,
    ) {
        let result: TemporalRsZonedDateTimeSinceWithProviderResult =
            rt::same_bytes(temporal_rs_zoned_date_time_since_with_provider(
                self.as_ffi().raw(),
                other.as_ffi().raw(),
                settings.as_ffi(),
                p.as_ffi().raw(),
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
    pub unsafe fn round_with_provider(
        &self,
        ret: Ptr<ResultZonedDateTime>,
        options: RoundingOptions,
        p: Ptr<Provider>,
    ) {
        let result: TemporalRsZonedDateTimeRoundWithProviderResult = rt::same_bytes(
            temporal_rs_zoned_date_time_round_with_provider(self.as_ffi().raw(), options.as_ffi(), p.as_ffi().raw()),
        );
        *ret.m() = {
            if result.is_ok {
                ResultZonedDateTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultZonedDateTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn hour(&self) -> u8 {
        let result = temporal_rs_zoned_date_time_hour(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn minute(&self) -> u8 {
        let result = temporal_rs_zoned_date_time_minute(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn second(&self) -> u8 {
        let result = temporal_rs_zoned_date_time_second(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn millisecond(&self) -> u16 {
        let result = temporal_rs_zoned_date_time_millisecond(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn microsecond(&self) -> u16 {
        let result = temporal_rs_zoned_date_time_microsecond(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn nanosecond(&self) -> u16 {
        let result = temporal_rs_zoned_date_time_nanosecond(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn calendar(&self) -> Ptr<Calendar> {
        let result = Ptr::new(temporal_rs_zoned_date_time_calendar(self.as_ffi().raw()));
        Calendar::from_ffi(result)
    }

    #[inline]
    pub unsafe fn year(&self) -> i32 {
        let result = temporal_rs_zoned_date_time_year(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn month(&self) -> u8 {
        let result = temporal_rs_zoned_date_time_month(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn month_code(&self, ret: Ptr<string>) {
        *ret.m() = string::new();
        let _output = rt::guard(ret);
        let mut write = write_from_string(ret);
        temporal_rs_zoned_date_time_month_code(self.as_ffi().raw(), write.p().raw());
        core::mem::forget(_output);
    }

    #[inline]
    pub unsafe fn day(&self) -> u8 {
        let result = temporal_rs_zoned_date_time_day(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn day_of_week(&self) -> u16 {
        let result = temporal_rs_zoned_date_time_day_of_week(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn day_of_year(&self) -> u16 {
        let result = temporal_rs_zoned_date_time_day_of_year(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn week_of_year(&self) -> optional_2<u8> {
        let result: TemporalRsZonedDateTimeWeekOfYearResult =
            rt::same_bytes(temporal_rs_zoned_date_time_week_of_year(self.as_ffi().raw()));
        if result.is_ok { optional_2::from_value_2(result.ok) } else { optional_2::<u8>::from_nullopt_t(NULLOPT) }
    }

    #[inline]
    pub unsafe fn year_of_week(&self) -> optional_2<i32> {
        let result: TemporalRsZonedDateTimeYearOfWeekResult =
            rt::same_bytes(temporal_rs_zoned_date_time_year_of_week(self.as_ffi().raw()));
        if result.is_ok { optional_2::from_value_2(result.ok) } else { optional_2::<i32>::from_nullopt_t(NULLOPT) }
    }

    #[inline]
    pub unsafe fn days_in_week(&self) -> u16 {
        let result = temporal_rs_zoned_date_time_days_in_week(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn days_in_month(&self) -> u16 {
        let result = temporal_rs_zoned_date_time_days_in_month(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn days_in_year(&self) -> u16 {
        let result = temporal_rs_zoned_date_time_days_in_year(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn months_in_year(&self) -> u16 {
        let result = temporal_rs_zoned_date_time_months_in_year(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn in_leap_year(&self) -> bool {
        let result = temporal_rs_zoned_date_time_in_leap_year(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn era(&self, ret: Ptr<string>) {
        *ret.m() = string::new();
        let _output = rt::guard(ret);
        let mut write = write_from_string(ret);
        temporal_rs_zoned_date_time_era(self.as_ffi().raw(), write.p().raw());
        core::mem::forget(_output);
    }

    #[inline]
    pub unsafe fn era_year(&self) -> optional_2<i32> {
        let result: TemporalRsZonedDateTimeEraYearResult =
            rt::same_bytes(temporal_rs_zoned_date_time_era_year(self.as_ffi().raw()));
        if result.is_ok { optional_2::from_value_2(result.ok) } else { optional_2::<i32>::from_nullopt_t(NULLOPT) }
    }

    #[inline]
    pub unsafe fn clone(&self) -> unique_ptr<Self, default_delete<Self>> {
        let result = Ptr::new(temporal_rs_zoned_date_time_clone(self.as_ffi().raw()));
        unique_ptr::with_ptr(Self::from_ffi(result))
    }

    #[inline]
    pub unsafe fn as_ffi(&self) -> Ptr<opaque::ZonedDateTime> { self.p().cast() }

    #[inline]
    pub unsafe fn from_ffi(ptr: Ptr<opaque::ZonedDateTime>) -> Ptr<Self> { ptr.cast() }

    #[inline]
    pub unsafe fn operator_delete(ptr: Ptr<rt::c_void>) {
        temporal_rs_zoned_date_time_destroy(ptr.raw() as *mut opaque::ZonedDateTime);
    }
}

rt::forward!(ZonedDateTime as OperatorDelete: operator_delete(ptr: Ptr<rt::c_void>) = Self::operator_delete);
