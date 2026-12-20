// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Instant.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Instant.hpp

use crate::imports::{
    temporal_rs_Instant_add, temporal_rs_Instant_clone, temporal_rs_Instant_compare, temporal_rs_Instant_destroy,
    temporal_rs_Instant_epoch_milliseconds, temporal_rs_Instant_epoch_nanoseconds,
    temporal_rs_Instant_from_epoch_milliseconds, temporal_rs_Instant_from_utf16, temporal_rs_Instant_from_utf8,
    temporal_rs_Instant_round, temporal_rs_Instant_since, temporal_rs_Instant_subtract,
    temporal_rs_Instant_to_ixdtf_string_with_provider, temporal_rs_Instant_to_zoned_date_time_iso_with_provider,
    temporal_rs_Instant_try_new, temporal_rs_Instant_until,
};
use crate::lib::__memory::unique_ptr::{unique_ptr_Duration, unique_ptr_Instant, unique_ptr_ZonedDateTime};
use crate::lib::__optional::optional::{__Cr_optional_15d95, __optional_storage_base_TimeZone};
use crate::lib::__string::char_traits::{char_traits_i8, char_traits_u16};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DifferenceSettings::temporal_rs_DifferenceSettings;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::I128Nanoseconds::temporal_rs_I128Nanoseconds;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingOptions::temporal_rs_RoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{capi_TemporalError,
temporal_rs_TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::{
    TimeZone_option, capi_TimeZone, temporal_rs_TimeZone,
};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ToStringRoundingOptions::temporal_rs_ToStringRoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatString16View,
DiplomatStringView, Err_, Ok_, WriteFromString, result, result_string_TemporalError};
use crate::opaque::{Duration, ZonedDateTime};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Instant {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Instant_try_new_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_Instant_try_new_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Instant {
        &raw const self.bytes as *mut *mut crate::opaque::Instant
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Instant_from_epoch_milliseconds_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_Instant_from_epoch_milliseconds_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Instant {
        &raw const self.bytes as *mut *mut crate::opaque::Instant
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Instant_from_utf8_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_Instant_from_utf8_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Instant {
        &raw const self.bytes as *mut *mut crate::opaque::Instant
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Instant_from_utf16_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_Instant_from_utf16_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Instant {
        &raw const self.bytes as *mut *mut crate::opaque::Instant
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Instant_add_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_Instant_add_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Instant {
        &raw const self.bytes as *mut *mut crate::opaque::Instant
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Instant_subtract_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_Instant_subtract_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Instant {
        &raw const self.bytes as *mut *mut crate::opaque::Instant
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Instant_since_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_Instant_since_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut Duration { &raw const self.bytes as *mut *mut Duration }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Instant_until_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_Instant_until_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut Duration { &raw const self.bytes as *mut *mut Duration }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Instant_round_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_Instant_round_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Instant {
        &raw const self.bytes as *mut *mut crate::opaque::Instant
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Instant_to_ixdtf_string_with_provider_result {
    pub err: capi_TemporalError,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Instant_to_zoned_date_time_iso_with_provider_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_Instant_to_zoned_date_time_iso_with_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut ZonedDateTime { &raw const self.bytes as *mut *mut ZonedDateTime }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

impl Instant {
    #[inline]
    pub unsafe fn try_new(
        ret: *mut result<unique_ptr_Instant, temporal_rs_TemporalError>,
        ns: temporal_rs_I128Nanoseconds,
    ) {
        let mut result = temporal_rs_Instant_try_new(ns.AsFFI());
        *ret = {
            if result.is_ok {
                <result<unique_ptr_Instant, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_Instant>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_Instant::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_Instant, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn from_epoch_milliseconds(
        ret: *mut result<unique_ptr_Instant, temporal_rs_TemporalError>,
        epoch_milliseconds: isize,
    ) {
        let mut result = temporal_rs_Instant_from_epoch_milliseconds(epoch_milliseconds);
        *ret = {
            if result.is_ok {
                <result<unique_ptr_Instant, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_Instant>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_Instant::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_Instant, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn from_utf8(
        ret: *mut result<unique_ptr_Instant, temporal_rs_TemporalError>,
        s: basic_string_view<i8, char_traits_i8>,
    ) {
        let mut result = temporal_rs_Instant_from_utf8(DiplomatStringView { data: s.data(), len: s.size() });
        *ret = {
            if result.is_ok {
                <result<unique_ptr_Instant, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_Instant>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_Instant::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_Instant, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn from_utf16(
        ret: *mut result<unique_ptr_Instant, temporal_rs_TemporalError>,
        s: basic_string_view<u16, char_traits_u16>,
    ) {
        let mut result = temporal_rs_Instant_from_utf16(DiplomatString16View { data: s.data(), len: s.size() });
        *ret = {
            if result.is_ok {
                <result<unique_ptr_Instant, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_Instant>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_Instant::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_Instant, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn add(
        ret: *mut result<unique_ptr_Instant, temporal_rs_TemporalError>,
        this: *const Self,
        duration: *const crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration,
    ) {
        let mut result = temporal_rs_Instant_add(Self::AsFFI(this), crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration::AsFFI(duration));
        *ret = {
            if result.is_ok {
                <result<unique_ptr_Instant, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_Instant>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_Instant::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_Instant, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn subtract(
        ret: *mut result<unique_ptr_Instant, temporal_rs_TemporalError>,
        this: *const Self,
        duration: *const crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration,
    ) {
        let mut result = temporal_rs_Instant_subtract(Self::AsFFI(this), crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration::AsFFI(duration));
        *ret = {
            if result.is_ok {
                <result<unique_ptr_Instant, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_Instant>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_Instant::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_Instant, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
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
        let mut result = temporal_rs_Instant_since(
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
    pub unsafe fn until(
        ret: *mut result<unique_ptr_Duration, temporal_rs_TemporalError>,
        this: *const Self,
        other: *const Self,
        settings: temporal_rs_DifferenceSettings,
    ) {
        let mut result = temporal_rs_Instant_until(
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
    pub unsafe fn round(
        ret: *mut result<unique_ptr_Instant, temporal_rs_TemporalError>,
        this: *const Self,
        options: temporal_rs_RoundingOptions,
    ) {
        let mut result =
            temporal_rs_Instant_round(Self::AsFFI(this), temporal_rs_RoundingOptions::AsFFI(&raw const options));
        *ret = {
            if result.is_ok {
                <result<unique_ptr_Instant, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_Instant>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_Instant::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_Instant, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn compare(this: *const Self, other: *const Self) -> i8 {
        let result = temporal_rs_Instant_compare(Self::AsFFI(this), Self::AsFFI(other));
        result
    }

    #[inline]
    pub unsafe fn epoch_milliseconds(this: *const Self) -> isize {
        let result = temporal_rs_Instant_epoch_milliseconds(Self::AsFFI(this));
        result
    }

    #[inline]
    pub unsafe fn epoch_nanoseconds(this: *const Self) -> temporal_rs_I128Nanoseconds {
        let result = temporal_rs_Instant_epoch_nanoseconds(Self::AsFFI(this));
        temporal_rs_I128Nanoseconds::FromFFI(result)
    }

    #[inline]
    pub unsafe fn to_ixdtf_string_with_provider(
        ret: *mut result_string_TemporalError,
        this: *const Self,
        mut zone: __Cr_optional_15d95<temporal_rs_TimeZone>,
        options: temporal_rs_ToStringRoundingOptions,
        p: *const Provider,
    ) {
        rt::local!(output, basic_string<i8>);
        <basic_string<i8>>::ctor(output);
        let _output = rt::guard(output);
        let mut write = WriteFromString(output);
        let result = temporal_rs_Instant_to_ixdtf_string_with_provider(
            Self::AsFFI(this),
            if __optional_storage_base_TimeZone::__Cr_has_value_const_8f61d(&raw const zone.base.base.base.base.base) {
                TimeZone_option {
                    ok: temporal_rs_TimeZone::AsFFI(__Cr_optional_15d95::<temporal_rs_TimeZone>::__Cr_value_8f9cf(
                        &raw mut zone,
                    )),
                    is_ok: true,
                }
            } else {
                TimeZone_option {
                    ok: capi_TimeZone { offset_minutes: 0, resolved_id: 0, normalized_id: 0, is_iana_id: false },
                    is_ok: false,
                }
            },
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
    pub unsafe fn to_zoned_date_time_iso_with_provider(
        ret: *mut result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>,
        this: *const Self,
        zone: temporal_rs_TimeZone,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_Instant_to_zoned_date_time_iso_with_provider(
            Self::AsFFI(this),
            temporal_rs_TimeZone::AsFFI(&raw const zone),
            Provider::AsFFI(p),
        );
        *ret = {
            if result.is_ok {
                <result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_T_640c7(&mut rt::scoped(Ok_::<unique_ptr_ZonedDateTime>::diplomat_new_T_45ef5(&mut rt::scoped(unique_ptr_ZonedDateTime::new_165(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime::FromFFI(*result.ok()))).0)).0)
            } else {
                <result<unique_ptr_ZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(
                    &mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())),
                )
            }
        };
    }

    #[inline]
    pub unsafe fn clone(this: *const Self) -> unique_ptr_Instant {
        let result = temporal_rs_Instant_clone(Self::AsFFI(this));
        unique_ptr_Instant::new_165(Self::FromFFI(result))
    }

    #[inline]
    pub unsafe fn AsFFI(this: *const Self) -> *const crate::opaque::Instant { this as *const crate::opaque::Instant }

    #[inline]
    pub unsafe fn FromFFI(ptr: *mut crate::opaque::Instant) -> *mut Self { ptr as *mut Self }

    #[inline]
    pub unsafe fn op_delete(ptr: *mut rt::c_void) { temporal_rs_Instant_destroy(ptr as *mut crate::opaque::Instant); }
}
