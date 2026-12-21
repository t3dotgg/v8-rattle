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
use crate::lib::optional::optional_3;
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
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Instant {
    pub _empty: u8,
}

impl Instant {
    pub unsafe fn since_plain(p0: *mut ResultDuration, p1: *const Self, p2: *const Self, p3: DifferenceSettings) {
        (*p1).since(Ptr::new(p0), Ptr::new(p2), p3)
    }

    pub unsafe fn until_plain(p0: *mut ResultDuration, p1: *const Self, p2: *const Self, p3: DifferenceSettings) {
        (*p1).until(Ptr::new(p0), Ptr::new(p2), p3)
    }

    pub unsafe fn to_ixdtf_string_with_provider_plain(
        p0: *mut result<string, TemporalError, VariantString>,
        p1: *const Self,
        p2: optional_3<TimeZone>,
        p3: ToStringRoundingOptions,
        p4: *const Provider,
    ) {
        (*p1).to_ixdtf_string_with_provider(Ptr::new(p0), p2, p3, Ptr::new(p4))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsInstantTryNewResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsInstantTryNewResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::Instant>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::Instant>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsInstantFromEpochMillisecondsResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsInstantFromEpochMillisecondsResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::Instant>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::Instant>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsInstantFromUtf8Result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsInstantFromUtf8Result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::Instant>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::Instant>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsInstantFromUtf16Result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsInstantFromUtf16Result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::Instant>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::Instant>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsInstantAddResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsInstantAddResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::Instant>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::Instant>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsInstantSubtractResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsInstantSubtractResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::Instant>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::Instant>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsInstantSinceResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsInstantSinceResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<Duration>> { Ptr::new(&raw const self.bytes as *mut Ptr<Duration>) }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsInstantUntilResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsInstantUntilResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<Duration>> { Ptr::new(&raw const self.bytes as *mut Ptr<Duration>) }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsInstantRoundResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsInstantRoundResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::Instant>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::Instant>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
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
    pub unsafe fn ok(&self) -> Ptr<Ptr<ZonedDateTime>> { Ptr::new(&raw const self.bytes as *mut Ptr<ZonedDateTime>) }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

impl Instant {
    #[inline]
    pub unsafe fn try_new(ret: Ptr<ResultInstant>, ns: I128Nanoseconds) {
        let result: TemporalRsInstantTryNewResult = rt::same_bytes(temporal_rs_instant_try_new(ns.as_ffi()));
        *ret.m() = {
            if result.is_ok {
                ResultInstant::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultInstant::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(&mut TemporalError::from_ffi(
                    *result.err(),
                )))))
            }
        };
    }

    #[inline]
    pub unsafe fn from_epoch_milliseconds(ret: Ptr<ResultInstant>, epoch_milliseconds: isize) {
        let result: TemporalRsInstantFromEpochMillisecondsResult =
            rt::same_bytes(temporal_rs_instant_from_epoch_milliseconds(epoch_milliseconds));
        *ret.m() = {
            if result.is_ok {
                ResultInstant::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultInstant::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(&mut TemporalError::from_ffi(
                    *result.err(),
                )))))
            }
        };
    }

    #[inline]
    pub unsafe fn from_utf8(ret: Ptr<ResultInstant>, s: string_view) {
        let result: TemporalRsInstantFromUtf8Result =
            rt::same_bytes(temporal_rs_instant_from_utf8(rt::same_bytes(DiplomatStringView {
                data: s.data(),
                len: s.size(),
            })));
        *ret.m() = {
            if result.is_ok {
                ResultInstant::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultInstant::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(&mut TemporalError::from_ffi(
                    *result.err(),
                )))))
            }
        };
    }

    #[inline]
    pub unsafe fn from_utf16(ret: Ptr<ResultInstant>, s: u16string_view) {
        let result: TemporalRsInstantFromUtf16Result =
            rt::same_bytes(temporal_rs_instant_from_utf16(rt::same_bytes(DiplomatString16View {
                data: s.data(),
                len: s.size(),
            })));
        *ret.m() = {
            if result.is_ok {
                ResultInstant::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultInstant::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(&mut TemporalError::from_ffi(
                    *result.err(),
                )))))
            }
        };
    }

    #[inline]
    pub unsafe fn add(
        &self,
        ret: Ptr<ResultInstant>,
        duration: Ptr<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration>,
    ) {
        let result: TemporalRsInstantAddResult =
            rt::same_bytes(temporal_rs_instant_add(self.as_ffi().raw(), duration.as_ffi().raw()));
        *ret.m() = {
            if result.is_ok {
                ResultInstant::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultInstant::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(&mut TemporalError::from_ffi(
                    *result.err(),
                )))))
            }
        };
    }

    #[inline]
    pub unsafe fn subtract(
        &self,
        ret: Ptr<ResultInstant>,
        duration: Ptr<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration>,
    ) {
        let result: TemporalRsInstantSubtractResult =
            rt::same_bytes(temporal_rs_instant_subtract(self.as_ffi().raw(), duration.as_ffi().raw()));
        *ret.m() = {
            if result.is_ok {
                ResultInstant::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultInstant::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(&mut TemporalError::from_ffi(
                    *result.err(),
                )))))
            }
        };
    }

    #[inline]
    pub unsafe fn since(&self, ret: Ptr<ResultDuration>, other: Ptr<Self>, settings: DifferenceSettings) {
        let result: TemporalRsInstantSinceResult =
            rt::same_bytes(temporal_rs_instant_since(self.as_ffi().raw(), other.as_ffi().raw(), settings.as_ffi()));
        *ret.m() = {
            if result.is_ok {
                ResultDuration::new(Ptr::to(&mut rt::scoped(Ok::new(Ptr::to(&mut rt::scoped(unique_ptr::<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration>>::with_ptr(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration::from_ffi(*result.ok()))).0))).0))
            } else {
                ResultDuration::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn until(&self, ret: Ptr<ResultDuration>, other: Ptr<Self>, settings: DifferenceSettings) {
        let result: TemporalRsInstantUntilResult =
            rt::same_bytes(temporal_rs_instant_until(self.as_ffi().raw(), other.as_ffi().raw(), settings.as_ffi()));
        *ret.m() = {
            if result.is_ok {
                ResultDuration::new(Ptr::to(&mut rt::scoped(Ok::new(Ptr::to(&mut rt::scoped(unique_ptr::<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration>>::with_ptr(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration::from_ffi(*result.ok()))).0))).0))
            } else {
                ResultDuration::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn round(&self, ret: Ptr<ResultInstant>, options: RoundingOptions) {
        let result: TemporalRsInstantRoundResult =
            rt::same_bytes(temporal_rs_instant_round(self.as_ffi().raw(), options.as_ffi()));
        *ret.m() = {
            if result.is_ok {
                ResultInstant::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultInstant::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(&mut TemporalError::from_ffi(
                    *result.err(),
                )))))
            }
        };
    }

    #[inline]
    pub unsafe fn compare(&self, other: Ptr<Self>) -> i8 {
        let result = temporal_rs_instant_compare(self.as_ffi().raw(), other.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn epoch_milliseconds(&self) -> isize {
        let result = temporal_rs_instant_epoch_milliseconds(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn epoch_nanoseconds(&self) -> I128Nanoseconds {
        let result = temporal_rs_instant_epoch_nanoseconds(self.as_ffi().raw());
        I128Nanoseconds::from_ffi(result)
    }

    #[inline]
    pub unsafe fn to_ixdtf_string_with_provider(
        &self,
        ret: Ptr<result<string, TemporalError, VariantString>>,
        zone: optional_3<TimeZone>,
        options: ToStringRoundingOptions,
        p: Ptr<Provider>,
    ) {
        rt::scoped!(string, output = string::new());
        let mut write = write_from_string(output.p());
        let result: TemporalRsInstantToIxdtfStringWithProviderResult =
            rt::same_bytes(temporal_rs_instant_to_ixdtf_string_with_provider(
                self.as_ffi().raw(),
                if zone.base.has_value_2() {
                    TimeZoneOption { ok: zone.value_mut_2().as_ffi(), is_ok: true }
                } else {
                    TimeZoneOption {
                        ok: CapiTimeZone { offset_minutes: 0, resolved_id: 0, normalized_id: 0, is_iana_id: false },
                        is_ok: false,
                    }
                },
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
    pub unsafe fn to_zoned_date_time_iso_with_provider(
        &self,
        ret: Ptr<ResultZonedDateTime>,
        zone: TimeZone,
        p: Ptr<Provider>,
    ) {
        let result: TemporalRsInstantToZonedDateTimeIsoWithProviderResult =
            rt::same_bytes(temporal_rs_instant_to_zoned_date_time_iso_with_provider(
                self.as_ffi().raw(),
                zone.as_ffi(),
                p.as_ffi().raw(),
            ));
        *ret.m() = {
            if result.is_ok {
                ResultZonedDateTime::new(Ptr::to(&mut rt::scoped(Ok::new(Ptr::to(&mut rt::scoped(unique_ptr::<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime>>::with_ptr(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime::from_ffi(*result.ok()))).0))).0))
            } else {
                ResultZonedDateTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn clone(&self) -> unique_ptr<Self, default_delete<Self>> {
        let result = Ptr::new(temporal_rs_instant_clone(self.as_ffi().raw()));
        unique_ptr::with_ptr(Self::from_ffi(result))
    }

    #[inline]
    pub unsafe fn as_ffi(&self) -> Ptr<opaque::Instant> { self.p().cast() }

    #[inline]
    pub unsafe fn from_ffi(ptr: Ptr<opaque::Instant>) -> Ptr<Self> { ptr.cast() }

    #[inline]
    pub unsafe fn operator_delete(ptr: Ptr<rt::c_void>) {
        temporal_rs_instant_destroy(ptr.raw() as *mut opaque::Instant);
    }
}

rt::forward!(Instant as OperatorDelete: operator_delete(ptr: Ptr<rt::c_void>) = Self::operator_delete);
