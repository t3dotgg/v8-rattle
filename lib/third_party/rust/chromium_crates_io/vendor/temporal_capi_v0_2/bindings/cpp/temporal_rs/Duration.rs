// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Duration.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Duration.hpp

use crate::opaque;
use crate::imports::{
    temporal_rs_duration_abs, temporal_rs_duration_add, temporal_rs_duration_clone,
    temporal_rs_duration_compare_with_provider, temporal_rs_duration_create, temporal_rs_duration_days,
    temporal_rs_duration_destroy, temporal_rs_duration_from_partial_duration, temporal_rs_duration_from_utf16,
    temporal_rs_duration_from_utf8, temporal_rs_duration_hours, temporal_rs_duration_microseconds,
    temporal_rs_duration_milliseconds, temporal_rs_duration_minutes, temporal_rs_duration_months,
    temporal_rs_duration_nanoseconds, temporal_rs_duration_negated, temporal_rs_duration_round_with_provider,
    temporal_rs_duration_seconds, temporal_rs_duration_sign, temporal_rs_duration_subtract,
    temporal_rs_duration_to_string, temporal_rs_duration_total_with_provider, temporal_rs_duration_weeks,
    temporal_rs_duration_years,
};
use crate::lib::memory::{OperatorDelete, default_delete, unique_ptr};
use crate::lib::string::string;
use crate::lib::string_view::{string_view, u16string_view};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDuration::PartialDuration;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RelativeTo::RelativeTo;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingOptions::RoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Sign::TemporalRsSign;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{CapiTemporalError,
TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ToStringRoundingOptions::ToStringRoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Unit::Unit;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatString16View,
DiplomatStringView, Err, Ok, ResultDuration, result, write_from_string};
use crate::lib::variant::{VariantF64, VariantI8I8, VariantString};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Duration {
    pub _empty: u8,
}

impl Duration {
    pub unsafe fn to_string_plain(
        p0: *mut result<string, TemporalError, VariantString>,
        p1: *const Self,
        p2: ToStringRoundingOptions,
    ) {
        (*p1).to_string(Ptr::new(p0), p2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsDurationCreateResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsDurationCreateResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::Duration>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::Duration>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsDurationFromPartialDurationResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsDurationFromPartialDurationResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::Duration>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::Duration>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsDurationFromUtf8Result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsDurationFromUtf8Result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::Duration>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::Duration>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsDurationFromUtf16Result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsDurationFromUtf16Result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::Duration>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::Duration>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsDurationAddResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsDurationAddResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::Duration>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::Duration>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsDurationSubtractResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsDurationSubtractResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::Duration>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::Duration>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsDurationToStringResult {
    pub err: CapiTemporalError,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsDurationRoundWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsDurationRoundWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::Duration>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::Duration>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsDurationCompareWithProviderResult {
    pub err: CapiTemporalError,
    pub is_ok: bool,
}

impl TemporalRsDurationCompareWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<i8> { Ptr::new(&raw const self.err as *mut i8) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsDurationTotalWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsDurationTotalWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<f64> { Ptr::new(&raw const self.bytes as *mut f64) }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

impl Duration {
    /// Temporary API until v8 can move off of it
    #[inline]
    pub unsafe fn create(
        ret: Ptr<ResultDuration>,
        years: isize,
        months: isize,
        weeks: isize,
        days: isize,
        hours: isize,
        minutes: isize,
        seconds: isize,
        milliseconds: isize,
        microseconds: f64,
        nanoseconds: f64,
    ) {
        let result: TemporalRsDurationCreateResult = rt::same_bytes(temporal_rs_duration_create(
            years,
            months,
            weeks,
            days,
            hours,
            minutes,
            seconds,
            milliseconds,
            microseconds,
            nanoseconds,
        ));
        *ret.m() = {
            if result.is_ok {
                ResultDuration::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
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
    pub unsafe fn from_partial_duration(ret: Ptr<ResultDuration>, partial: PartialDuration) {
        let result: TemporalRsDurationFromPartialDurationResult =
            rt::same_bytes(temporal_rs_duration_from_partial_duration(partial.as_ffi()));
        *ret.m() = {
            if result.is_ok {
                ResultDuration::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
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
    pub unsafe fn from_utf8(ret: Ptr<ResultDuration>, s: string_view) {
        let result: TemporalRsDurationFromUtf8Result =
            rt::same_bytes(temporal_rs_duration_from_utf8(rt::same_bytes(DiplomatStringView {
                data: s.data(),
                len: s.size(),
            })));
        *ret.m() = {
            if result.is_ok {
                ResultDuration::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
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
    pub unsafe fn from_utf16(ret: Ptr<ResultDuration>, s: u16string_view) {
        let result: TemporalRsDurationFromUtf16Result =
            rt::same_bytes(temporal_rs_duration_from_utf16(rt::same_bytes(DiplomatString16View {
                data: s.data(),
                len: s.size(),
            })));
        *ret.m() = {
            if result.is_ok {
                ResultDuration::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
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
    pub unsafe fn years(&self) -> isize {
        let result = temporal_rs_duration_years(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn months(&self) -> isize {
        let result = temporal_rs_duration_months(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn weeks(&self) -> isize {
        let result = temporal_rs_duration_weeks(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn days(&self) -> isize {
        let result = temporal_rs_duration_days(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn hours(&self) -> isize {
        let result = temporal_rs_duration_hours(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn minutes(&self) -> isize {
        let result = temporal_rs_duration_minutes(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn seconds(&self) -> isize {
        let result = temporal_rs_duration_seconds(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn milliseconds(&self) -> isize {
        let result = temporal_rs_duration_milliseconds(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn microseconds(&self) -> f64 {
        let result = temporal_rs_duration_microseconds(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn nanoseconds(&self) -> f64 {
        let result = temporal_rs_duration_nanoseconds(self.as_ffi().raw());
        result
    }

    #[inline]
    pub unsafe fn sign(&self) -> TemporalRsSign {
        let result = temporal_rs_duration_sign(self.as_ffi().raw());
        TemporalRsSign::from_ffi(result)
    }

    #[inline]
    pub unsafe fn abs(&self) -> unique_ptr<Self, default_delete<Self>> {
        let result = Ptr::new(temporal_rs_duration_abs(self.as_ffi().raw()));
        unique_ptr::with_ptr(Self::from_ffi(result))
    }

    #[inline]
    pub unsafe fn negated(&self) -> unique_ptr<Self, default_delete<Self>> {
        let result = Ptr::new(temporal_rs_duration_negated(self.as_ffi().raw()));
        unique_ptr::with_ptr(Self::from_ffi(result))
    }

    #[inline]
    pub unsafe fn add(&self, ret: Ptr<ResultDuration>, other: Ptr<Self>) {
        let result: TemporalRsDurationAddResult =
            rt::same_bytes(temporal_rs_duration_add(self.as_ffi().raw(), other.as_ffi().raw()));
        *ret.m() = {
            if result.is_ok {
                ResultDuration::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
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
    pub unsafe fn subtract(&self, ret: Ptr<ResultDuration>, other: Ptr<Self>) {
        let result: TemporalRsDurationSubtractResult =
            rt::same_bytes(temporal_rs_duration_subtract(self.as_ffi().raw(), other.as_ffi().raw()));
        *ret.m() = {
            if result.is_ok {
                ResultDuration::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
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
    pub unsafe fn to_string(
        &self,
        ret: Ptr<result<string, TemporalError, VariantString>>,
        options: ToStringRoundingOptions,
    ) {
        rt::scoped!(string, output = string::new());
        let mut write = write_from_string(output.p());
        let result: TemporalRsDurationToStringResult =
            rt::same_bytes(temporal_rs_duration_to_string(self.as_ffi().raw(), options.as_ffi(), write.p().raw()));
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
    pub unsafe fn round_with_provider(
        &self,
        ret: Ptr<ResultDuration>,
        options: RoundingOptions,
        relative_to: RelativeTo,
        p: Ptr<Provider>,
    ) {
        let result: TemporalRsDurationRoundWithProviderResult =
            rt::same_bytes(temporal_rs_duration_round_with_provider(
                self.as_ffi().raw(),
                options.as_ffi(),
                rt::same_bytes(relative_to.as_ffi()),
                p.as_ffi().raw(),
            ));
        *ret.m() = {
            if result.is_ok {
                ResultDuration::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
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
    pub unsafe fn compare_with_provider(
        &self,
        other: Ptr<Self>,
        relative_to: RelativeTo,
        p: Ptr<Provider>,
    ) -> result<i8, TemporalError, VariantI8I8> {
        let result: TemporalRsDurationCompareWithProviderResult =
            rt::same_bytes(temporal_rs_duration_compare_with_provider(
                self.as_ffi().raw(),
                other.as_ffi().raw(),
                rt::same_bytes(relative_to.as_ffi()),
                p.as_ffi().raw(),
            ));
        if result.is_ok {
            result::<i8, TemporalError, VariantI8I8>::from_ok_move(Ok::from_copy(*result.ok()))
        } else {
            result::<i8, TemporalError, VariantI8I8>::from_err_2(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                &mut TemporalError::from_ffi(result.err),
            ))))
        }
    }

    #[inline]
    pub unsafe fn total_with_provider(
        &self,
        unit: Unit,
        relative_to: RelativeTo,
        p: Ptr<Provider>,
    ) -> result<f64, TemporalError, VariantF64> {
        let result: TemporalRsDurationTotalWithProviderResult =
            rt::same_bytes(temporal_rs_duration_total_with_provider(
                self.as_ffi().raw(),
                unit.as_ffi(),
                rt::same_bytes(relative_to.as_ffi()),
                p.as_ffi().raw(),
            ));
        if result.is_ok {
            result::<f64, TemporalError, VariantF64>::from_ok_move(Ok::from_copy(*result.ok()))
        } else {
            result::<f64, TemporalError, VariantF64>::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                &mut TemporalError::from_ffi(*result.err()),
            ))))
        }
    }

    #[inline]
    pub unsafe fn clone(&self) -> unique_ptr<Self, default_delete<Self>> {
        let result = Ptr::new(temporal_rs_duration_clone(self.as_ffi().raw()));
        unique_ptr::with_ptr(Self::from_ffi(result))
    }

    #[inline]
    pub unsafe fn as_ffi(&self) -> Ptr<opaque::Duration> { self.p().cast() }

    #[inline]
    pub unsafe fn from_ffi(ptr: Ptr<opaque::Duration>) -> Ptr<Self> { ptr.cast() }

    #[inline]
    pub unsafe fn operator_delete(ptr: Ptr<rt::c_void>) {
        temporal_rs_duration_destroy(ptr.raw() as *mut opaque::Duration);
    }
}

rt::forward!(Duration as OperatorDelete: operator_delete(ptr: Ptr<rt::c_void>) = Self::operator_delete);
