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
use crate::lib::memory::UniquePtrDuration;
use crate::lib::string::{CharTraitsI8, CharTraitsU16, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDuration::PartialDuration;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RelativeTo::TemporalRsRelativeTo;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingOptions::RoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Sign::TemporalRsSign;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{CapiTemporalError,
TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ToStringRoundingOptions::ToStringRoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Unit::Unit;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatString16View,
DiplomatStringView, Err, Ok, ResultF64, ResultI8, ResultString, result, write_from_string};
use crate::src::objects::string_forwarding_table::OperatorDelete;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Duration {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsDurationCreateResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsDurationCreateResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::Duration { &raw const self.bytes as *mut *mut opaque::Duration }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsDurationFromPartialDurationResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsDurationFromPartialDurationResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::Duration { &raw const self.bytes as *mut *mut opaque::Duration }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsDurationFromUtf8Result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsDurationFromUtf8Result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::Duration { &raw const self.bytes as *mut *mut opaque::Duration }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsDurationFromUtf16Result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsDurationFromUtf16Result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::Duration { &raw const self.bytes as *mut *mut opaque::Duration }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsDurationAddResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsDurationAddResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::Duration { &raw const self.bytes as *mut *mut opaque::Duration }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsDurationSubtractResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsDurationSubtractResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::Duration { &raw const self.bytes as *mut *mut opaque::Duration }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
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
    pub unsafe fn ok(&self) -> *mut *mut opaque::Duration { &raw const self.bytes as *mut *mut opaque::Duration }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsDurationCompareWithProviderResult {
    pub err: CapiTemporalError,
    pub is_ok: bool,
}

impl TemporalRsDurationCompareWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut i8 { &raw const self.err as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsDurationTotalWithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsDurationTotalWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut f64 { &raw const self.bytes as *mut f64 }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

impl Duration {
    /// *
    /// Temporary API until v8 can move off of it
    #[inline]
    pub unsafe fn create(
        ret: *mut result<UniquePtrDuration, TemporalError>,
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
        let mut result = temporal_rs_duration_create(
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
        );
        *ret = {
            if result.is_ok {
                <result<UniquePtrDuration, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrDuration>::new(
                        &mut rt::scoped(UniquePtrDuration::with_p(Self::from_ffi(*result.ok()))).0,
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
    pub unsafe fn from_partial_duration(ret: *mut result<UniquePtrDuration, TemporalError>, partial: PartialDuration) {
        let mut result = temporal_rs_duration_from_partial_duration(PartialDuration::as_ffi(&raw const partial));
        *ret = {
            if result.is_ok {
                <result<UniquePtrDuration, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrDuration>::new(
                        &mut rt::scoped(UniquePtrDuration::with_p(Self::from_ffi(*result.ok()))).0,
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
    pub unsafe fn from_utf8(
        ret: *mut result<UniquePtrDuration, TemporalError>,
        s: basic_string_view<i8, CharTraitsI8>,
    ) {
        let mut result = temporal_rs_duration_from_utf8(DiplomatStringView { data: s.data(), len: s.size() });
        *ret = {
            if result.is_ok {
                <result<UniquePtrDuration, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrDuration>::new(
                        &mut rt::scoped(UniquePtrDuration::with_p(Self::from_ffi(*result.ok()))).0,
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
    pub unsafe fn from_utf16(
        ret: *mut result<UniquePtrDuration, TemporalError>,
        s: basic_string_view<u16, CharTraitsU16>,
    ) {
        let mut result = temporal_rs_duration_from_utf16(DiplomatString16View { data: s.data(), len: s.size() });
        *ret = {
            if result.is_ok {
                <result<UniquePtrDuration, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrDuration>::new(
                        &mut rt::scoped(UniquePtrDuration::with_p(Self::from_ffi(*result.ok()))).0,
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
    pub unsafe fn years(this: *const Self) -> isize {
        let result = temporal_rs_duration_years(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn months(this: *const Self) -> isize {
        let result = temporal_rs_duration_months(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn weeks(this: *const Self) -> isize {
        let result = temporal_rs_duration_weeks(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn days(this: *const Self) -> isize {
        let result = temporal_rs_duration_days(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn hours(this: *const Self) -> isize {
        let result = temporal_rs_duration_hours(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn minutes(this: *const Self) -> isize {
        let result = temporal_rs_duration_minutes(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn seconds(this: *const Self) -> isize {
        let result = temporal_rs_duration_seconds(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn milliseconds(this: *const Self) -> isize {
        let result = temporal_rs_duration_milliseconds(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn microseconds(this: *const Self) -> f64 {
        let result = temporal_rs_duration_microseconds(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn nanoseconds(this: *const Self) -> f64 {
        let result = temporal_rs_duration_nanoseconds(Self::as_ffi(this));
        result
    }

    #[inline]
    pub unsafe fn sign(this: *const Self) -> TemporalRsSign {
        let result = temporal_rs_duration_sign(Self::as_ffi(this));
        TemporalRsSign::from_ffi(result)
    }

    #[inline]
    pub unsafe fn abs(this: *const Self) -> UniquePtrDuration {
        let result = temporal_rs_duration_abs(Self::as_ffi(this));
        UniquePtrDuration::with_p(Self::from_ffi(result))
    }

    #[inline]
    pub unsafe fn negated(this: *const Self) -> UniquePtrDuration {
        let result = temporal_rs_duration_negated(Self::as_ffi(this));
        UniquePtrDuration::with_p(Self::from_ffi(result))
    }

    #[inline]
    pub unsafe fn add(ret: *mut result<UniquePtrDuration, TemporalError>, this: *const Self, other: *const Self) {
        let mut result = temporal_rs_duration_add(Self::as_ffi(this), Self::as_ffi(other));
        *ret = {
            if result.is_ok {
                <result<UniquePtrDuration, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrDuration>::new(
                        &mut rt::scoped(UniquePtrDuration::with_p(Self::from_ffi(*result.ok()))).0,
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
    pub unsafe fn subtract(ret: *mut result<UniquePtrDuration, TemporalError>, this: *const Self, other: *const Self) {
        let mut result = temporal_rs_duration_subtract(Self::as_ffi(this), Self::as_ffi(other));
        *ret = {
            if result.is_ok {
                <result<UniquePtrDuration, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrDuration>::new(
                        &mut rt::scoped(UniquePtrDuration::with_p(Self::from_ffi(*result.ok()))).0,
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
    pub unsafe fn to_string(ret: *mut ResultString, this: *const Self, options: ToStringRoundingOptions) {
        rt::object!(basic_string<i8>, output = <basic_string<i8>>::construct());
        let mut write = write_from_string(output);
        let result = temporal_rs_duration_to_string(
            Self::as_ffi(this),
            ToStringRoundingOptions::as_ffi(&raw const options),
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
    pub unsafe fn round_with_provider(
        ret: *mut result<UniquePtrDuration, TemporalError>,
        this: *const Self,
        options: RoundingOptions,
        relative_to: TemporalRsRelativeTo,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_duration_round_with_provider(
            Self::as_ffi(this),
            RoundingOptions::as_ffi(&raw const options),
            relative_to.as_ffi(),
            Provider::as_ffi(p),
        );
        *ret = {
            if result.is_ok {
                <result<UniquePtrDuration, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrDuration>::new(
                        &mut rt::scoped(UniquePtrDuration::with_p(Self::from_ffi(*result.ok()))).0,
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
    pub unsafe fn compare_with_provider(
        this: *const Self,
        other: *const Self,
        relative_to: TemporalRsRelativeTo,
        p: *const Provider,
    ) -> ResultI8 {
        let mut result = temporal_rs_duration_compare_with_provider(
            Self::as_ffi(this),
            Self::as_ffi(other),
            relative_to.as_ffi(),
            Provider::as_ffi(p),
        );
        if result.is_ok {
            ResultI8::from_ok_move(Ok::<i8>::from_i(*result.ok()))
        } else {
            ResultI8::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(result.err)))
        }
    }

    #[inline]
    pub unsafe fn total_with_provider(
        this: *const Self,
        unit: Unit,
        relative_to: TemporalRsRelativeTo,
        p: *const Provider,
    ) -> ResultF64 {
        let mut result = temporal_rs_duration_total_with_provider(
            Self::as_ffi(this),
            unit.as_ffi(),
            relative_to.as_ffi(),
            Provider::as_ffi(p),
        );
        if result.is_ok {
            ResultF64::from_ok_move(Ok::<f64>::from_i(*result.ok()))
        } else {
            ResultF64::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(*result.err())))
        }
    }

    #[inline]
    pub unsafe fn clone(this: *const Self) -> UniquePtrDuration {
        let result = temporal_rs_duration_clone(Self::as_ffi(this));
        UniquePtrDuration::with_p(Self::from_ffi(result))
    }

    #[inline]
    pub unsafe fn as_ffi(this: *const Self) -> *const opaque::Duration { this as *const opaque::Duration }

    #[inline]
    pub unsafe fn from_ffi(ptr: *mut opaque::Duration) -> *mut Self { ptr as *mut Self }

    #[inline]
    pub unsafe fn operator_delete(ptr: *mut rt::c_void) { temporal_rs_duration_destroy(ptr as *mut opaque::Duration); }
}

impl OperatorDelete for Duration {
    #[inline(always)]
    unsafe fn operator_delete(ptr: *mut rt::c_void) { Duration::operator_delete(ptr) }
}
