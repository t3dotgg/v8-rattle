// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Instant.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Instant.hpp

use crate::opaque;
use crate::imports::{
    temporal_rs_instant_add, temporal_rs_instant_clone, temporal_rs_instant_compare, temporal_rs_instant_destroy,
    temporal_rs_instant_epoch_milliseconds, temporal_rs_instant_epoch_nanoseconds,
    temporal_rs_instant_from_epoch_milliseconds, temporal_rs_instant_from_utf16, temporal_rs_instant_from_utf8,
    temporal_rs_instant_round, temporal_rs_instant_since, temporal_rs_instant_subtract,
    temporal_rs_instant_to_ixdtf_string_with_provider, temporal_rs_instant_to_zoned_date_time_iso_with_provider,
    temporal_rs_instant_try_new, temporal_rs_instant_until,
};
use crate::lib::memory::{OperatorDelete, default_delete, unique_ptr};
use crate::lib::optional::{OptionalDestructBaseTrue, __optional_storage_base, optional};
use crate::lib::string::string;
use crate::lib::string_view::{string_view, u16string_view};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DifferenceSettings::DifferenceSettings;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::I128Nanoseconds::I128Nanoseconds;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingOptions::RoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{CapiTemporalError,
TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::{
    CapiTimeZone, TimeZone, TimeZoneOption,
};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ToStringRoundingOptions::ToStringRoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatString16View,
DiplomatStringView, Err, Ok, ResultDuration, ResultInstant, ResultZonedDateTime, result, write_from_string};
use crate::lib::variant::VariantString;
use crate::opaque::{Duration, ZonedDateTime};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Instant {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsInstantTryNewResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsInstantTryNewResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::Instant { &raw const self.bytes as *mut *mut opaque::Instant }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsInstantFromEpochMillisecondsResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsInstantFromEpochMillisecondsResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::Instant { &raw const self.bytes as *mut *mut opaque::Instant }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsInstantFromUtf8Result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsInstantFromUtf8Result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::Instant { &raw const self.bytes as *mut *mut opaque::Instant }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsInstantFromUtf16Result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsInstantFromUtf16Result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::Instant { &raw const self.bytes as *mut *mut opaque::Instant }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsInstantAddResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsInstantAddResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::Instant { &raw const self.bytes as *mut *mut opaque::Instant }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsInstantSubtractResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsInstantSubtractResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::Instant { &raw const self.bytes as *mut *mut opaque::Instant }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsInstantSinceResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsInstantSinceResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut Duration { &raw const self.bytes as *mut *mut Duration }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsInstantUntilResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsInstantUntilResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut Duration { &raw const self.bytes as *mut *mut Duration }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsInstantRoundResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsInstantRoundResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::Instant { &raw const self.bytes as *mut *mut opaque::Instant }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsInstantToIxdtfStringWithProviderResult {
    pub err: CapiTemporalError,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsInstantToZonedDateTimeIsoWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsInstantToZonedDateTimeIsoWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut ZonedDateTime { &raw const self.bytes as *mut *mut ZonedDateTime }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

impl Instant {
    #[inline]
    pub unsafe fn try_new(ret: *mut ResultInstant, ns: I128Nanoseconds) {
        let mut result = temporal_rs_instant_try_new(ns.as_ffi());
        *ret = {
            if result.is_ok {
                ResultInstant::new(
                    &mut rt::scoped(Ok::<unique_ptr<Self, default_delete<Self>>>::new(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_p(Self::from_ffi(*result.ok())))
                            .0,
                    ))
                    .0,
                )
            } else {
                ResultInstant::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn from_epoch_milliseconds(ret: *mut ResultInstant, epoch_milliseconds: isize) {
        let mut result = temporal_rs_instant_from_epoch_milliseconds(epoch_milliseconds);
        *ret = {
            if result.is_ok {
                ResultInstant::new(
                    &mut rt::scoped(Ok::<unique_ptr<Self, default_delete<Self>>>::new(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_p(Self::from_ffi(*result.ok())))
                            .0,
                    ))
                    .0,
                )
            } else {
                ResultInstant::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn from_utf8(ret: *mut ResultInstant, s: string_view) {
        let mut result = temporal_rs_instant_from_utf8(DiplomatStringView { data: s.data(), len: s.size() });
        *ret = {
            if result.is_ok {
                ResultInstant::new(
                    &mut rt::scoped(Ok::<unique_ptr<Self, default_delete<Self>>>::new(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_p(Self::from_ffi(*result.ok())))
                            .0,
                    ))
                    .0,
                )
            } else {
                ResultInstant::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn from_utf16(ret: *mut ResultInstant, s: u16string_view) {
        let mut result = temporal_rs_instant_from_utf16(DiplomatString16View { data: s.data(), len: s.size() });
        *ret = {
            if result.is_ok {
                ResultInstant::new(
                    &mut rt::scoped(Ok::<unique_ptr<Self, default_delete<Self>>>::new(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_p(Self::from_ffi(*result.ok())))
                            .0,
                    ))
                    .0,
                )
            } else {
                ResultInstant::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn add(
        ret: *mut ResultInstant,
        this: *const Self,
        duration: *const crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration,
    ) {
        let mut result = temporal_rs_instant_add(Self::as_ffi(this), crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration::as_ffi(duration));
        *ret = {
            if result.is_ok {
                ResultInstant::new(
                    &mut rt::scoped(Ok::<unique_ptr<Self, default_delete<Self>>>::new(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_p(Self::from_ffi(*result.ok())))
                            .0,
                    ))
                    .0,
                )
            } else {
                ResultInstant::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn subtract(
        ret: *mut ResultInstant,
        this: *const Self,
        duration: *const crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration,
    ) {
        let mut result = temporal_rs_instant_subtract(Self::as_ffi(this), crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration::as_ffi(duration));
        *ret = {
            if result.is_ok {
                ResultInstant::new(
                    &mut rt::scoped(Ok::<unique_ptr<Self, default_delete<Self>>>::new(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_p(Self::from_ffi(*result.ok())))
                            .0,
                    ))
                    .0,
                )
            } else {
                ResultInstant::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn since(ret: *mut ResultDuration, this: *const Self, other: *const Self, settings: DifferenceSettings) {
        let mut result = temporal_rs_instant_since(
            Self::as_ffi(this),
            Self::as_ffi(other),
            DifferenceSettings::as_ffi(&raw const settings),
        );
        *ret = {
            if result.is_ok {
                ResultDuration::new(&mut rt::scoped(Ok::<unique_ptr<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration>>>::new(&mut rt::scoped(unique_ptr::<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration>>::with_p(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration::from_ffi(*result.ok()))).0)).0)
            } else {
                ResultDuration::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn until(ret: *mut ResultDuration, this: *const Self, other: *const Self, settings: DifferenceSettings) {
        let mut result = temporal_rs_instant_until(
            Self::as_ffi(this),
            Self::as_ffi(other),
            DifferenceSettings::as_ffi(&raw const settings),
        );
        *ret = {
            if result.is_ok {
                ResultDuration::new(&mut rt::scoped(Ok::<unique_ptr<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration>>>::new(&mut rt::scoped(unique_ptr::<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration>>::with_p(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration::from_ffi(*result.ok()))).0)).0)
            } else {
                ResultDuration::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn round(ret: *mut ResultInstant, this: *const Self, options: RoundingOptions) {
        let mut result = temporal_rs_instant_round(Self::as_ffi(this), RoundingOptions::as_ffi(&raw const options));
        *ret = {
            if result.is_ok {
                ResultInstant::new(
                    &mut rt::scoped(Ok::<unique_ptr<Self, default_delete<Self>>>::new(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_p(Self::from_ffi(*result.ok())))
                            .0,
                    ))
                    .0,
                )
            } else {
                ResultInstant::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn compare(this: *const Self, other: *const Self) -> i8 {
        let result = temporal_rs_instant_compare(Self::as_ffi(this), Self::as_ffi(other));
        result
    }

    #[inline]
    pub unsafe fn epoch_milliseconds(this: *const Self) -> isize {
        let result = temporal_rs_instant_epoch_milliseconds(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn epoch_nanoseconds(this: *const Self) -> I128Nanoseconds {
        let result = temporal_rs_instant_epoch_nanoseconds(Self::as_ffi(this));
        I128Nanoseconds::from_ffi(result)
    }

    #[inline]
    pub unsafe fn to_ixdtf_string_with_provider(
        ret: *mut result<string, TemporalError, VariantString>,
        this: *const Self,
        mut zone: optional<TimeZone>,
        options: ToStringRoundingOptions,
        p: *const Provider,
    ) {
        rt::scoped!(string, output = string::new());
        let mut write = write_from_string(&raw mut output);
        let result = temporal_rs_instant_to_ixdtf_string_with_provider(
            Self::as_ffi(this),
            if __optional_storage_base::<TimeZone, OptionalDestructBaseTrue<TimeZone>>::has_value_2(
                &raw const zone.base.base.base.base.base,
            ) {
                TimeZoneOption { ok: TimeZone::as_ffi(optional::<TimeZone>::value_mut_2(&raw mut zone)), is_ok: true }
            } else {
                TimeZoneOption {
                    ok: CapiTimeZone { offset_minutes: 0, resolved_id: 0, normalized_id: 0, is_iana_id: false },
                    is_ok: false,
                }
            },
            ToStringRoundingOptions::as_ffi(&raw const options),
            Provider::as_ffi(p),
            &raw mut write,
        );
        *ret = {
            if result.is_ok {
                result::<string, TemporalError, VariantString>::new(
                    &mut rt::scoped(Ok::<string>::new(&raw mut output)).0,
                )
            } else {
                result::<string, TemporalError, VariantString>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(result.err),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn to_zoned_date_time_iso_with_provider(
        ret: *mut ResultZonedDateTime,
        this: *const Self,
        zone: TimeZone,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_instant_to_zoned_date_time_iso_with_provider(
            Self::as_ffi(this),
            TimeZone::as_ffi(&raw const zone),
            Provider::as_ffi(p),
        );
        *ret = {
            if result.is_ok {
                ResultZonedDateTime::new(&mut rt::scoped(Ok::<unique_ptr<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime>>>::new(&mut rt::scoped(unique_ptr::<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime>>::with_p(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime::from_ffi(*result.ok()))).0)).0)
            } else {
                ResultZonedDateTime::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(
                    *result.err(),
                )))
            }
        };
    }

    #[inline]
    pub unsafe fn clone(this: *const Self) -> unique_ptr<Self, default_delete<Self>> {
        let result = temporal_rs_instant_clone(Self::as_ffi(this));
        unique_ptr::with_p(Self::from_ffi(result))
    }

    #[inline]
    pub unsafe fn as_ffi(this: *const Self) -> *const opaque::Instant { this as *const opaque::Instant }

    #[inline]
    pub unsafe fn from_ffi(ptr: *mut opaque::Instant) -> *mut Self { ptr as *mut Self }

    #[inline]
    pub unsafe fn operator_delete(ptr: *mut rt::c_void) { temporal_rs_instant_destroy(ptr as *mut opaque::Instant); }
}

rt::forward!(Instant as OperatorDelete: operator_delete(ptr: *mut rt::c_void) = Self::operator_delete);
