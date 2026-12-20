// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PlainTime.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PlainTime.hpp

use crate::imports::{
    temporal_rs_PlainTime_add, temporal_rs_PlainTime_clone, temporal_rs_PlainTime_compare,
    temporal_rs_PlainTime_destroy, temporal_rs_PlainTime_epoch_ms_for_utc, temporal_rs_PlainTime_equals,
    temporal_rs_PlainTime_from_partial, temporal_rs_PlainTime_from_utf16, temporal_rs_PlainTime_from_utf8,
    temporal_rs_PlainTime_hour, temporal_rs_PlainTime_microsecond, temporal_rs_PlainTime_millisecond,
    temporal_rs_PlainTime_minute, temporal_rs_PlainTime_nanosecond, temporal_rs_PlainTime_round,
    temporal_rs_PlainTime_second, temporal_rs_PlainTime_since, temporal_rs_PlainTime_subtract,
    temporal_rs_PlainTime_to_ixdtf_string, temporal_rs_PlainTime_try_new, temporal_rs_PlainTime_until,
    temporal_rs_PlainTime_with,
};
use crate::lib::__memory::unique_ptr::{unique_ptr_Duration, unique_ptr_PlainTime};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::{char_traits_i8, char_traits_u16};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ArithmeticOverflow::{ArithmeticOverflow_option,
temporal_rs_ArithmeticOverflow};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DifferenceSettings::temporal_rs_DifferenceSettings;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialTime::temporal_rs_PartialTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingOptions::temporal_rs_RoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{capi_TemporalError,
temporal_rs_TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ToStringRoundingOptions::temporal_rs_ToStringRoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatString16View,
DiplomatStringView, Err_, Ok_, WriteFromString, result, result_isize_TemporalError, result_string_TemporalError};
use crate::opaque::Duration;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainTime {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainTime_try_new_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainTime_try_new_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::PlainTime {
        &raw const self.bytes as *mut *mut crate::opaque::PlainTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainTime_from_partial_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainTime_from_partial_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::PlainTime {
        &raw const self.bytes as *mut *mut crate::opaque::PlainTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainTime_epoch_ms_for_utc_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainTime_epoch_ms_for_utc_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut isize { &raw const self.bytes as *mut isize }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainTime_with_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainTime_with_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::PlainTime {
        &raw const self.bytes as *mut *mut crate::opaque::PlainTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainTime_from_utf8_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainTime_from_utf8_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::PlainTime {
        &raw const self.bytes as *mut *mut crate::opaque::PlainTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainTime_from_utf16_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainTime_from_utf16_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::PlainTime {
        &raw const self.bytes as *mut *mut crate::opaque::PlainTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainTime_add_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainTime_add_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::PlainTime {
        &raw const self.bytes as *mut *mut crate::opaque::PlainTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainTime_subtract_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainTime_subtract_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::PlainTime {
        &raw const self.bytes as *mut *mut crate::opaque::PlainTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainTime_until_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainTime_until_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut Duration { &raw const self.bytes as *mut *mut Duration }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainTime_since_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainTime_since_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut Duration { &raw const self.bytes as *mut *mut Duration }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainTime_round_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_PlainTime_round_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::PlainTime {
        &raw const self.bytes as *mut *mut crate::opaque::PlainTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PlainTime_to_ixdtf_string_result {
    pub err: capi_TemporalError,
    pub is_ok: bool,
}

impl PlainTime {
    #[inline]
    pub unsafe fn try_new(
        ret: *mut result<unique_ptr_PlainTime, temporal_rs_TemporalError>,
        hour: u8,
        minute: u8,
        second: u8,
        millisecond: u16,
        microsecond: u16,
        nanosecond: u16,
    ) {
        let mut result = temporal_rs_PlainTime_try_new(hour, minute, second, millisecond, microsecond, nanosecond);
        *ret = {
            if result.is_ok {
                <result<unique_ptr_PlainTime, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_PlainTime>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_PlainTime::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_PlainTime, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn from_partial(
        ret: *mut result<unique_ptr_PlainTime, temporal_rs_TemporalError>,
        partial: temporal_rs_PartialTime,
        mut overflow: __Cr_optional_15d95<temporal_rs_ArithmeticOverflow>,
    ) {
        let mut result = temporal_rs_PlainTime_from_partial(
            temporal_rs_PartialTime::AsFFI(&raw const partial),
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
                <result<unique_ptr_PlainTime, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_PlainTime>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_PlainTime::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_PlainTime, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn epoch_ms_for_utc(this: *const Self) -> result_isize_TemporalError {
        let mut result = temporal_rs_PlainTime_epoch_ms_for_utc(Self::AsFFI(this));
        if result.is_ok {
            result_isize_TemporalError::diplomat_new_T_863f9(Ok_::<isize>::new_154(*result.ok()))
        } else {
            result_isize_TemporalError::diplomat_new_Err__TemporalError_ref_96df9(
                &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
            )
        }
    }

    #[inline]
    pub unsafe fn with(
        ret: *mut result<unique_ptr_PlainTime, temporal_rs_TemporalError>,
        this: *const Self,
        partial: temporal_rs_PartialTime,
        mut overflow: __Cr_optional_15d95<temporal_rs_ArithmeticOverflow>,
    ) {
        let mut result = temporal_rs_PlainTime_with(
            Self::AsFFI(this),
            temporal_rs_PartialTime::AsFFI(&raw const partial),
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
                <result<unique_ptr_PlainTime, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_PlainTime>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_PlainTime::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_PlainTime, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn from_utf8(
        ret: *mut result<unique_ptr_PlainTime, temporal_rs_TemporalError>,
        s: basic_string_view<i8, char_traits_i8>,
    ) {
        let mut result = temporal_rs_PlainTime_from_utf8(DiplomatStringView { data: s.data(), len: s.size() });
        *ret = {
            if result.is_ok {
                <result<unique_ptr_PlainTime, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_PlainTime>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_PlainTime::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_PlainTime, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn from_utf16(
        ret: *mut result<unique_ptr_PlainTime, temporal_rs_TemporalError>,
        s: basic_string_view<u16, char_traits_u16>,
    ) {
        let mut result = temporal_rs_PlainTime_from_utf16(DiplomatString16View { data: s.data(), len: s.size() });
        *ret = {
            if result.is_ok {
                <result<unique_ptr_PlainTime, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_PlainTime>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_PlainTime::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_PlainTime, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn hour(this: *const Self) -> u8 {
        let result = temporal_rs_PlainTime_hour(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn minute(this: *const Self) -> u8 {
        let result = temporal_rs_PlainTime_minute(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn second(this: *const Self) -> u8 {
        let result = temporal_rs_PlainTime_second(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn millisecond(this: *const Self) -> u16 {
        let result = temporal_rs_PlainTime_millisecond(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn microsecond(this: *const Self) -> u16 {
        let result = temporal_rs_PlainTime_microsecond(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn nanosecond(this: *const Self) -> u16 {
        let result = temporal_rs_PlainTime_nanosecond(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn add(
        ret: *mut result<unique_ptr_PlainTime, temporal_rs_TemporalError>,
        this: *const Self,
        duration: *const crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration,
    ) {
        let mut result = temporal_rs_PlainTime_add(Self::AsFFI(this), crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration::AsFFI(duration));
        *ret = {
            if result.is_ok {
                <result<unique_ptr_PlainTime, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_PlainTime>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_PlainTime::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_PlainTime, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn subtract(
        ret: *mut result<unique_ptr_PlainTime, temporal_rs_TemporalError>,
        this: *const Self,
        duration: *const crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration,
    ) {
        let mut result = temporal_rs_PlainTime_subtract(Self::AsFFI(this), crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration::AsFFI(duration));
        *ret = {
            if result.is_ok {
                <result<unique_ptr_PlainTime, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_PlainTime>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_PlainTime::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_PlainTime, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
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
        let mut result = temporal_rs_PlainTime_until(
            Self::AsFFI(this),
            Self::AsFFI(other),
            temporal_rs_DifferenceSettings::AsFFI(&raw const settings),
        );
        *ret = {
            if result.is_ok {
                <result<unique_ptr_Duration, temporal_rs_TemporalError>>::diplomat_new_T_640c7(&mut rt::scoped(Ok_::<unique_ptr_Duration>::diplomat_new_T_45ef5(&mut rt::scoped(unique_ptr_Duration::new_165(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration::FromFFI(*result.ok()))).0)).0)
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
        let mut result = temporal_rs_PlainTime_since(
            Self::AsFFI(this),
            Self::AsFFI(other),
            temporal_rs_DifferenceSettings::AsFFI(&raw const settings),
        );
        *ret = {
            if result.is_ok {
                <result<unique_ptr_Duration, temporal_rs_TemporalError>>::diplomat_new_T_640c7(&mut rt::scoped(Ok_::<unique_ptr_Duration>::diplomat_new_T_45ef5(&mut rt::scoped(unique_ptr_Duration::new_165(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration::FromFFI(*result.ok()))).0)).0)
            } else {
                <result<unique_ptr_Duration, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, other: *const Self) -> bool {
        let result = temporal_rs_PlainTime_equals(Self::AsFFI(this), Self::AsFFI(other));
        result
    }

    #[inline]
    pub unsafe fn compare(one: *const Self, two: *const Self) -> i8 {
        let result = temporal_rs_PlainTime_compare(Self::AsFFI(one), Self::AsFFI(two));
        result
    }

    #[inline]
    pub unsafe fn round(
        ret: *mut result<unique_ptr_PlainTime, temporal_rs_TemporalError>,
        this: *const Self,
        options: temporal_rs_RoundingOptions,
    ) {
        let mut result =
            temporal_rs_PlainTime_round(Self::AsFFI(this), temporal_rs_RoundingOptions::AsFFI(&raw const options));
        *ret = {
            if result.is_ok {
                <result<unique_ptr_PlainTime, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_PlainTime>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_PlainTime::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_PlainTime, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn to_ixdtf_string(
        ret: *mut result_string_TemporalError,
        this: *const Self,
        options: temporal_rs_ToStringRoundingOptions,
    ) {
        rt::local!(output, basic_string<i8>);
        <basic_string<i8>>::ctor(output);
        let _output = rt::guard(output);
        let mut write = WriteFromString(output);
        let result = temporal_rs_PlainTime_to_ixdtf_string(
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
    pub unsafe fn clone(this: *const Self) -> unique_ptr_PlainTime {
        let result = temporal_rs_PlainTime_clone(Self::AsFFI(this));
        unique_ptr_PlainTime::new_165(Self::FromFFI(result))
    }

    #[inline]
    pub unsafe fn AsFFI(this: *const Self) -> *const crate::opaque::PlainTime {
        this as *const crate::opaque::PlainTime
    }

    #[inline]
    pub unsafe fn FromFFI(ptr: *mut crate::opaque::PlainTime) -> *mut Self { ptr as *mut Self }

    #[inline]
    pub unsafe fn op_delete(ptr: *mut rt::c_void) {
        temporal_rs_PlainTime_destroy(ptr as *mut crate::opaque::PlainTime);
    }
}
