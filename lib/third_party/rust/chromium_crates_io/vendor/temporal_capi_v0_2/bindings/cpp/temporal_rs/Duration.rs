// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Duration.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Duration.hpp

use crate::imports::{
    temporal_rs_Duration_abs, temporal_rs_Duration_add, temporal_rs_Duration_clone,
    temporal_rs_Duration_compare_with_provider, temporal_rs_Duration_create, temporal_rs_Duration_days,
    temporal_rs_Duration_destroy, temporal_rs_Duration_from_partial_duration, temporal_rs_Duration_from_utf16,
    temporal_rs_Duration_from_utf8, temporal_rs_Duration_hours, temporal_rs_Duration_microseconds,
    temporal_rs_Duration_milliseconds, temporal_rs_Duration_minutes, temporal_rs_Duration_months,
    temporal_rs_Duration_nanoseconds, temporal_rs_Duration_negated, temporal_rs_Duration_round_with_provider,
    temporal_rs_Duration_seconds, temporal_rs_Duration_sign, temporal_rs_Duration_subtract,
    temporal_rs_Duration_to_string, temporal_rs_Duration_total_with_provider, temporal_rs_Duration_weeks,
    temporal_rs_Duration_years,
};
use crate::lib::__memory::unique_ptr::unique_ptr_Duration;
use crate::lib::__string::char_traits::{char_traits_i8, char_traits_u16};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDuration::temporal_rs_PartialDuration;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RelativeTo::temporal_rs_RelativeTo;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingOptions::temporal_rs_RoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Sign::temporal_rs_Sign;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{capi_TemporalError,
temporal_rs_TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ToStringRoundingOptions::temporal_rs_ToStringRoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Unit::temporal_rs_Unit;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatString16View,
DiplomatStringView, Err_, Ok_, WriteFromString, result, result_f64_TemporalError, result_i8_TemporalError, result_string_TemporalError};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Duration {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Duration_create_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_Duration_create_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Duration {
        &raw const self.bytes as *mut *mut crate::opaque::Duration
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Duration_from_partial_duration_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_Duration_from_partial_duration_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Duration {
        &raw const self.bytes as *mut *mut crate::opaque::Duration
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Duration_from_utf8_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_Duration_from_utf8_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Duration {
        &raw const self.bytes as *mut *mut crate::opaque::Duration
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Duration_from_utf16_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_Duration_from_utf16_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Duration {
        &raw const self.bytes as *mut *mut crate::opaque::Duration
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Duration_add_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_Duration_add_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Duration {
        &raw const self.bytes as *mut *mut crate::opaque::Duration
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Duration_subtract_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_Duration_subtract_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Duration {
        &raw const self.bytes as *mut *mut crate::opaque::Duration
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Duration_to_string_result {
    pub err: capi_TemporalError,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Duration_round_with_provider_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_Duration_round_with_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Duration {
        &raw const self.bytes as *mut *mut crate::opaque::Duration
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Duration_compare_with_provider_result {
    pub err: capi_TemporalError,
    pub is_ok: bool,
}

impl temporal_rs_Duration_compare_with_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut i8 { &raw const self.err as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Duration_total_with_provider_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_Duration_total_with_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut f64 { &raw const self.bytes as *mut f64 }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

impl Duration {
    /// *
    /// Temporary API until v8 can move off of it
    #[inline]
    pub unsafe fn create(
        ret: *mut result<unique_ptr_Duration, temporal_rs_TemporalError>,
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
        let mut result = temporal_rs_Duration_create(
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
                <result<unique_ptr_Duration, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_Duration>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_Duration::new_165(Self::FromFFI(*result.ok()))).0,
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
    pub unsafe fn from_partial_duration(
        ret: *mut result<unique_ptr_Duration, temporal_rs_TemporalError>,
        partial: temporal_rs_PartialDuration,
    ) {
        let mut result =
            temporal_rs_Duration_from_partial_duration(temporal_rs_PartialDuration::AsFFI(&raw const partial));
        *ret = {
            if result.is_ok {
                <result<unique_ptr_Duration, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_Duration>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_Duration::new_165(Self::FromFFI(*result.ok()))).0,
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
    pub unsafe fn from_utf8(
        ret: *mut result<unique_ptr_Duration, temporal_rs_TemporalError>,
        s: basic_string_view<i8, char_traits_i8>,
    ) {
        let mut result = temporal_rs_Duration_from_utf8(DiplomatStringView { data: s.data(), len: s.size() });
        *ret = {
            if result.is_ok {
                <result<unique_ptr_Duration, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_Duration>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_Duration::new_165(Self::FromFFI(*result.ok()))).0,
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
    pub unsafe fn from_utf16(
        ret: *mut result<unique_ptr_Duration, temporal_rs_TemporalError>,
        s: basic_string_view<u16, char_traits_u16>,
    ) {
        let mut result = temporal_rs_Duration_from_utf16(DiplomatString16View { data: s.data(), len: s.size() });
        *ret = {
            if result.is_ok {
                <result<unique_ptr_Duration, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_Duration>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_Duration::new_165(Self::FromFFI(*result.ok()))).0,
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
    pub unsafe fn years(this: *const Self) -> isize {
        let result = temporal_rs_Duration_years(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn months(this: *const Self) -> isize {
        let result = temporal_rs_Duration_months(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn weeks(this: *const Self) -> isize {
        let result = temporal_rs_Duration_weeks(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn days(this: *const Self) -> isize {
        let result = temporal_rs_Duration_days(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn hours(this: *const Self) -> isize {
        let result = temporal_rs_Duration_hours(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn minutes(this: *const Self) -> isize {
        let result = temporal_rs_Duration_minutes(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn seconds(this: *const Self) -> isize {
        let result = temporal_rs_Duration_seconds(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn milliseconds(this: *const Self) -> isize {
        let result = temporal_rs_Duration_milliseconds(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn microseconds(this: *const Self) -> f64 {
        let result = temporal_rs_Duration_microseconds(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn nanoseconds(this: *const Self) -> f64 {
        let result = temporal_rs_Duration_nanoseconds(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn sign(this: *const Self) -> temporal_rs_Sign {
        let result = temporal_rs_Duration_sign(Self::AsFFI(this));
        temporal_rs_Sign::FromFFI(result)
    }

    #[inline]
    pub unsafe fn abs(this: *const Self) -> unique_ptr_Duration {
        let result = temporal_rs_Duration_abs(Self::AsFFI(this));
        unique_ptr_Duration::new_165(Self::FromFFI(result))
    }

    #[inline]
    pub unsafe fn negated(this: *const Self) -> unique_ptr_Duration {
        let result = temporal_rs_Duration_negated(Self::AsFFI(this));
        unique_ptr_Duration::new_165(Self::FromFFI(result))
    }

    #[inline]
    pub unsafe fn add(
        ret: *mut result<unique_ptr_Duration, temporal_rs_TemporalError>,
        this: *const Self,
        other: *const Self,
    ) {
        let mut result = temporal_rs_Duration_add(Self::AsFFI(this), Self::AsFFI(other));
        *ret = {
            if result.is_ok {
                <result<unique_ptr_Duration, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_Duration>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_Duration::new_165(Self::FromFFI(*result.ok()))).0,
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
    pub unsafe fn subtract(
        ret: *mut result<unique_ptr_Duration, temporal_rs_TemporalError>,
        this: *const Self,
        other: *const Self,
    ) {
        let mut result = temporal_rs_Duration_subtract(Self::AsFFI(this), Self::AsFFI(other));
        *ret = {
            if result.is_ok {
                <result<unique_ptr_Duration, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_Duration>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_Duration::new_165(Self::FromFFI(*result.ok()))).0,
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
    pub unsafe fn to_string(
        ret: *mut result_string_TemporalError,
        this: *const Self,
        options: temporal_rs_ToStringRoundingOptions,
    ) {
        rt::local!(output, basic_string<i8>);
        <basic_string<i8>>::ctor(output);
        let _output = rt::guard(output);
        let mut write = WriteFromString(output);
        let result = temporal_rs_Duration_to_string(
            Self::AsFFI(this),
            temporal_rs_ToStringRoundingOptions::AsFFI(&raw const options),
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
    pub unsafe fn round_with_provider(
        ret: *mut result<unique_ptr_Duration, temporal_rs_TemporalError>,
        this: *const Self,
        options: temporal_rs_RoundingOptions,
        relative_to: temporal_rs_RelativeTo,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_Duration_round_with_provider(
            Self::AsFFI(this),
            temporal_rs_RoundingOptions::AsFFI(&raw const options),
            relative_to.AsFFI(),
            Provider::AsFFI(p),
        );
        *ret = {
            if result.is_ok {
                <result<unique_ptr_Duration, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_Duration>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_Duration::new_165(Self::FromFFI(*result.ok()))).0,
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
    pub unsafe fn compare_with_provider(
        this: *const Self,
        other: *const Self,
        relative_to: temporal_rs_RelativeTo,
        p: *const Provider,
    ) -> result_i8_TemporalError {
        let mut result = temporal_rs_Duration_compare_with_provider(
            Self::AsFFI(this),
            Self::AsFFI(other),
            relative_to.AsFFI(),
            Provider::AsFFI(p),
        );
        if result.is_ok {
            result_i8_TemporalError::diplomat_new_T_e50bb(Ok_::<i8>::new_154(*result.ok()))
        } else {
            result_i8_TemporalError::diplomat_new_Err__TemporalError_ref_48ed9(
                &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(result.err)),
            )
        }
    }

    #[inline]
    pub unsafe fn total_with_provider(
        this: *const Self,
        unit: temporal_rs_Unit,
        relative_to: temporal_rs_RelativeTo,
        p: *const Provider,
    ) -> result_f64_TemporalError {
        let mut result = temporal_rs_Duration_total_with_provider(
            Self::AsFFI(this),
            unit.AsFFI(),
            relative_to.AsFFI(),
            Provider::AsFFI(p),
        );
        if result.is_ok {
            result_f64_TemporalError::diplomat_new_T_863f9(Ok_::<f64>::new_154(*result.ok()))
        } else {
            result_f64_TemporalError::diplomat_new_Err__TemporalError_ref_96df9(
                &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
            )
        }
    }

    #[inline]
    pub unsafe fn clone(this: *const Self) -> unique_ptr_Duration {
        let result = temporal_rs_Duration_clone(Self::AsFFI(this));
        unique_ptr_Duration::new_165(Self::FromFFI(result))
    }

    #[inline]
    pub unsafe fn AsFFI(this: *const Self) -> *const crate::opaque::Duration { this as *const crate::opaque::Duration }

    #[inline]
    pub unsafe fn FromFFI(ptr: *mut crate::opaque::Duration) -> *mut Self { ptr as *mut Self }

    #[inline]
    pub unsafe fn op_delete(ptr: *mut rt::c_void) { temporal_rs_Duration_destroy(ptr as *mut crate::opaque::Duration); }
}
