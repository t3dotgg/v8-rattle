// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PlainTime.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PlainTime.hpp

use crate::opaque;
use crate::imports::{
    temporal_rs_plain_time_add, temporal_rs_plain_time_clone, temporal_rs_plain_time_compare,
    temporal_rs_plain_time_destroy, temporal_rs_plain_time_epoch_ms_for_utc, temporal_rs_plain_time_equals,
    temporal_rs_plain_time_from_partial, temporal_rs_plain_time_from_utf16, temporal_rs_plain_time_from_utf8,
    temporal_rs_plain_time_hour, temporal_rs_plain_time_microsecond, temporal_rs_plain_time_millisecond,
    temporal_rs_plain_time_minute, temporal_rs_plain_time_nanosecond, temporal_rs_plain_time_round,
    temporal_rs_plain_time_second, temporal_rs_plain_time_since, temporal_rs_plain_time_subtract,
    temporal_rs_plain_time_to_ixdtf_string, temporal_rs_plain_time_try_new, temporal_rs_plain_time_until,
    temporal_rs_plain_time_with,
};
use crate::lib::memory::{OperatorDelete, default_delete, unique_ptr};
use crate::lib::optional::optional_3;
use crate::lib::string::string;
use crate::lib::string_view::{string_view, u16string_view};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ArithmeticOverflow::{ArithmeticOverflow,
ArithmeticOverflowOption};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DifferenceSettings::DifferenceSettings;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialTime::PartialTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingOptions::RoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{CapiTemporalError,
TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ToStringRoundingOptions::ToStringRoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatString16View,
DiplomatStringView, Err, Ok, ResultDuration, ResultPlainTime, result, write_from_string};
use crate::lib::variant::{VariantIsize, VariantString};
use crate::opaque::Duration;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainTime {
    pub _empty: u8,
}

impl PlainTime {
    pub unsafe fn until_plain(p0: *mut ResultDuration, p1: *const Self, p2: *const Self, p3: DifferenceSettings) {
        (*p1).until(Ptr::new(p0), Ptr::new(p2), p3)
    }

    pub unsafe fn since_plain(p0: *mut ResultDuration, p1: *const Self, p2: *const Self, p3: DifferenceSettings) {
        (*p1).since(Ptr::new(p0), Ptr::new(p2), p3)
    }

    pub unsafe fn to_ixdtf_string_plain(
        p0: *mut result<string, TemporalError, VariantString>,
        p1: *const Self,
        p2: ToStringRoundingOptions,
    ) {
        (*p1).to_ixdtf_string(Ptr::new(p0), p2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainTimeTryNewResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainTimeTryNewResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainTimeFromPartialResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainTimeFromPartialResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainTimeEpochMsForUtcResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainTimeEpochMsForUtcResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<isize> { Ptr::new(&raw const self.bytes as *mut isize) }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainTimeWithResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainTimeWithResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainTimeFromUtf8Result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainTimeFromUtf8Result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainTimeFromUtf16Result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainTimeFromUtf16Result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainTimeAddResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainTimeAddResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainTimeSubtractResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainTimeSubtractResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainTimeUntilResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainTimeUntilResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<Duration>> { Ptr::new(&raw const self.bytes as *mut Ptr<Duration>) }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainTimeSinceResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainTimeSinceResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<Duration>> { Ptr::new(&raw const self.bytes as *mut Ptr<Duration>) }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainTimeRoundResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsPlainTimeRoundResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::PlainTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::PlainTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsPlainTimeToIxdtfStringResult {
    pub err: CapiTemporalError,
    pub is_ok: bool,
}

impl PlainTime {
    #[inline]
    pub unsafe fn try_new(
        ret: Ptr<ResultPlainTime>,
        hour: u8,
        minute: u8,
        second: u8,
        millisecond: u16,
        microsecond: u16,
        nanosecond: u16,
    ) {
        let result: TemporalRsPlainTimeTryNewResult =
            rt::same_bytes(temporal_rs_plain_time_try_new(hour, minute, second, millisecond, microsecond, nanosecond));
        *ret.m() = {
            if result.is_ok {
                ResultPlainTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn from_partial(
        ret: Ptr<ResultPlainTime>,
        partial: PartialTime,
        overflow: optional_3<ArithmeticOverflow>,
    ) {
        let result: TemporalRsPlainTimeFromPartialResult = rt::same_bytes(temporal_rs_plain_time_from_partial(
            partial.as_ffi(),
            rt::same_bytes::<ArithmeticOverflowOption, usize>(if overflow.base.has_value() {
                ArithmeticOverflowOption { ok: overflow.value_mut().as_ffi(), is_ok: true }
            } else {
                ArithmeticOverflowOption { ok: 0, is_ok: false }
            }),
        ));
        *ret.m() = {
            if result.is_ok {
                ResultPlainTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn epoch_ms_for_utc(&self) -> result<isize, TemporalError, VariantIsize> {
        let result: TemporalRsPlainTimeEpochMsForUtcResult =
            rt::same_bytes(temporal_rs_plain_time_epoch_ms_for_utc(self.as_ffi().raw()));
        if result.is_ok {
            result::<isize, TemporalError, VariantIsize>::from_ok_move(Ok::from_copy(*result.ok()))
        } else {
            result::<isize, TemporalError, VariantIsize>::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                &mut TemporalError::from_ffi(*result.err()),
            ))))
        }
    }

    #[inline]
    pub unsafe fn with(
        &self,
        ret: Ptr<ResultPlainTime>,
        partial: PartialTime,
        overflow: optional_3<ArithmeticOverflow>,
    ) {
        let result: TemporalRsPlainTimeWithResult = rt::same_bytes(temporal_rs_plain_time_with(
            self.as_ffi().raw(),
            partial.as_ffi(),
            rt::same_bytes::<ArithmeticOverflowOption, usize>(if overflow.base.has_value() {
                ArithmeticOverflowOption { ok: overflow.value_mut().as_ffi(), is_ok: true }
            } else {
                ArithmeticOverflowOption { ok: 0, is_ok: false }
            }),
        ));
        *ret.m() = {
            if result.is_ok {
                ResultPlainTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn from_utf8(ret: Ptr<ResultPlainTime>, s: string_view) {
        let result: TemporalRsPlainTimeFromUtf8Result =
            rt::same_bytes(temporal_rs_plain_time_from_utf8(rt::same_bytes(DiplomatStringView {
                data: s.data(),
                len: s.size(),
            })));
        *ret.m() = {
            if result.is_ok {
                ResultPlainTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn from_utf16(ret: Ptr<ResultPlainTime>, s: u16string_view) {
        let result: TemporalRsPlainTimeFromUtf16Result =
            rt::same_bytes(temporal_rs_plain_time_from_utf16(rt::same_bytes(DiplomatString16View {
                data: s.data(),
                len: s.size(),
            })));
        *ret.m() = {
            if result.is_ok {
                ResultPlainTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn hour(&self) -> u8 {
        let result = temporal_rs_plain_time_hour(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn minute(&self) -> u8 {
        let result = temporal_rs_plain_time_minute(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn second(&self) -> u8 {
        let result = temporal_rs_plain_time_second(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn millisecond(&self) -> u16 {
        let result = temporal_rs_plain_time_millisecond(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn microsecond(&self) -> u16 {
        let result = temporal_rs_plain_time_microsecond(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn nanosecond(&self) -> u16 {
        let result = temporal_rs_plain_time_nanosecond(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn add(
        &self,
        ret: Ptr<ResultPlainTime>,
        duration: Ptr<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration>,
    ) {
        let result: TemporalRsPlainTimeAddResult =
            rt::same_bytes(temporal_rs_plain_time_add(self.as_ffi().raw(), duration.as_ffi().raw()));
        *ret.m() = {
            if result.is_ok {
                ResultPlainTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn subtract(
        &self,
        ret: Ptr<ResultPlainTime>,
        duration: Ptr<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration>,
    ) {
        let result: TemporalRsPlainTimeSubtractResult =
            rt::same_bytes(temporal_rs_plain_time_subtract(self.as_ffi().raw(), duration.as_ffi().raw()));
        *ret.m() = {
            if result.is_ok {
                ResultPlainTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn until(&self, ret: Ptr<ResultDuration>, other: Ptr<Self>, settings: DifferenceSettings) {
        let result: TemporalRsPlainTimeUntilResult =
            rt::same_bytes(temporal_rs_plain_time_until(self.as_ffi().raw(), other.as_ffi().raw(), settings.as_ffi()));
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
    pub unsafe fn since(&self, ret: Ptr<ResultDuration>, other: Ptr<Self>, settings: DifferenceSettings) {
        let result: TemporalRsPlainTimeSinceResult =
            rt::same_bytes(temporal_rs_plain_time_since(self.as_ffi().raw(), other.as_ffi().raw(), settings.as_ffi()));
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
    pub unsafe fn equals(&self, other: Ptr<Self>) -> bool {
        let result = temporal_rs_plain_time_equals(self.as_ffi().raw(), other.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn compare(one: Ptr<Self>, two: Ptr<Self>) -> i8 {
        let result = temporal_rs_plain_time_compare(one.as_ffi().raw(), two.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn round(&self, ret: Ptr<ResultPlainTime>, options: RoundingOptions) {
        let result: TemporalRsPlainTimeRoundResult =
            rt::same_bytes(temporal_rs_plain_time_round(self.as_ffi().raw(), options.as_ffi()));
        *ret.m() = {
            if result.is_ok {
                ResultPlainTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultPlainTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn to_ixdtf_string(
        &self,
        ret: Ptr<result<string, TemporalError, VariantString>>,
        options: ToStringRoundingOptions,
    ) {
        rt::scoped!(string, output = string::new());
        let mut write = write_from_string(output.p());
        let result: TemporalRsPlainTimeToIxdtfStringResult = rt::same_bytes(temporal_rs_plain_time_to_ixdtf_string(
            self.as_ffi().raw(),
            options.as_ffi(),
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
    pub unsafe fn clone(&self) -> unique_ptr<Self, default_delete<Self>> {
        let result = Ptr::new(temporal_rs_plain_time_clone(self.as_ffi().raw()));
        unique_ptr::with_ptr(Self::from_ffi(result))
    }

    #[inline]
    pub unsafe fn as_ffi(&self) -> Ptr<opaque::PlainTime> { self.p().cast() }

    #[inline]
    pub unsafe fn from_ffi(ptr: Ptr<opaque::PlainTime>) -> Ptr<Self> { ptr.cast() }

    #[inline]
    pub unsafe fn operator_delete(ptr: Ptr<rt::c_void>) {
        temporal_rs_plain_time_destroy(ptr.raw() as *mut opaque::PlainTime);
    }
}

rt::forward!(PlainTime as OperatorDelete: operator_delete(ptr: Ptr<rt::c_void>) = Self::operator_delete);
