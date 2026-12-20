// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Instant.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Instant.hpp

use crate::imports::{
    temporal_rs_Instant_add, temporal_rs_Instant_clone, temporal_rs_Instant_compare, temporal_rs_Instant_destroy,
    temporal_rs_Instant_epoch_milliseconds, temporal_rs_Instant_epoch_nanoseconds,
    temporal_rs_Instant_from_epoch_milliseconds, temporal_rs_Instant_from_utf16, temporal_rs_Instant_from_utf8,
    temporal_rs_Instant_round, temporal_rs_Instant_since, temporal_rs_Instant_subtract,
    temporal_rs_Instant_to_ixdtf_string_with_provider, temporal_rs_Instant_to_zoned_date_time_iso_with_provider,
    temporal_rs_Instant_try_new, temporal_rs_Instant_until,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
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
    DiplomatStringView, Err__TemporalError, Ok__string, Ok__unique_ptr_Duration, Ok__unique_ptr_Instant, Ok__unique_ptr_ZonedDateTime,
WriteFromString, result_c981, result_c9b7, result_string_TemporalError, result_unique_ptr_Instant_TemporalError};
use crate::opaque::{Duration, ZonedDateTime};
use crate::src::copies::lib::__memory::unique_ptr::{unique_ptr_Duration, unique_ptr_Instant, unique_ptr_ZonedDateTime};
use crate::src::copies::lib::__optional::optional::{__optional_storage_base_TimeZone, optional_TimeZone};
use crate::src::copies::lib::string_view::u16string_view;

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
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Instant { &raw const *self as *mut *mut crate::opaque::Instant }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Instant_from_epoch_milliseconds_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_Instant_from_epoch_milliseconds_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Instant { &raw const *self as *mut *mut crate::opaque::Instant }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Instant_from_utf8_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_Instant_from_utf8_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Instant { &raw const *self as *mut *mut crate::opaque::Instant }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Instant_from_utf16_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_Instant_from_utf16_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Instant { &raw const *self as *mut *mut crate::opaque::Instant }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Instant_add_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_Instant_add_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Instant { &raw const *self as *mut *mut crate::opaque::Instant }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Instant_subtract_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_Instant_subtract_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Instant { &raw const *self as *mut *mut crate::opaque::Instant }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Instant_since_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_Instant_since_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut Duration { &raw const *self as *mut *mut Duration }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Instant_until_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_Instant_until_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut Duration { &raw const *self as *mut *mut Duration }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Instant_round_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_Instant_round_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::Instant { &raw const *self as *mut *mut crate::opaque::Instant }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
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
    pub unsafe fn ok(&self) -> *mut *mut ZonedDateTime { &raw const *self as *mut *mut ZonedDateTime }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

impl Instant {
    #[inline]
    pub unsafe fn try_new(ret: *mut result_unique_ptr_Instant_TemporalError, ns: temporal_rs_I128Nanoseconds) {
        let mut result = temporal_rs_Instant_try_new(ns.AsFFI());
        *ret = {
            if result.is_ok {
                result_unique_ptr_Instant_TemporalError::new_Ok__unique_ptr_Instant_ref(
                    &mut rt::scoped(Ok__unique_ptr_Instant::new(
                        &mut rt::scoped(unique_ptr_Instant::new_default_delete_Instant_0_Instant_ptr(Self::FromFFI(
                            *result.ok(),
                        )))
                        .0,
                    ))
                    .0,
                )
            } else {
                result_unique_ptr_Instant_TemporalError::new(&mut Err__TemporalError::new(
                    &mut temporal_rs_TemporalError::FromFFI(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn from_epoch_milliseconds(
        ret: *mut result_unique_ptr_Instant_TemporalError,
        epoch_milliseconds: isize,
    ) {
        let mut result = temporal_rs_Instant_from_epoch_milliseconds(epoch_milliseconds);
        *ret = {
            if result.is_ok {
                result_unique_ptr_Instant_TemporalError::new_Ok__unique_ptr_Instant_ref(
                    &mut rt::scoped(Ok__unique_ptr_Instant::new(
                        &mut rt::scoped(unique_ptr_Instant::new_default_delete_Instant_0_Instant_ptr(Self::FromFFI(
                            *result.ok(),
                        )))
                        .0,
                    ))
                    .0,
                )
            } else {
                result_unique_ptr_Instant_TemporalError::new(&mut Err__TemporalError::new(
                    &mut temporal_rs_TemporalError::FromFFI(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn from_utf8(ret: *mut result_unique_ptr_Instant_TemporalError, s: string_view) {
        let mut result = temporal_rs_Instant_from_utf8(DiplomatStringView {
            data: s.__Cr_data_const_6cc5d(),
            len: s.__Cr_size_const_ed89c(),
        });
        *ret = {
            if result.is_ok {
                result_unique_ptr_Instant_TemporalError::new_Ok__unique_ptr_Instant_ref(
                    &mut rt::scoped(Ok__unique_ptr_Instant::new(
                        &mut rt::scoped(unique_ptr_Instant::new_default_delete_Instant_0_Instant_ptr(Self::FromFFI(
                            *result.ok(),
                        )))
                        .0,
                    ))
                    .0,
                )
            } else {
                result_unique_ptr_Instant_TemporalError::new(&mut Err__TemporalError::new(
                    &mut temporal_rs_TemporalError::FromFFI(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn from_utf16(ret: *mut result_unique_ptr_Instant_TemporalError, s: u16string_view) {
        let mut result = temporal_rs_Instant_from_utf16(DiplomatString16View { data: s.data(), len: s.size() });
        *ret = {
            if result.is_ok {
                result_unique_ptr_Instant_TemporalError::new_Ok__unique_ptr_Instant_ref(
                    &mut rt::scoped(Ok__unique_ptr_Instant::new(
                        &mut rt::scoped(unique_ptr_Instant::new_default_delete_Instant_0_Instant_ptr(Self::FromFFI(
                            *result.ok(),
                        )))
                        .0,
                    ))
                    .0,
                )
            } else {
                result_unique_ptr_Instant_TemporalError::new(&mut Err__TemporalError::new(
                    &mut temporal_rs_TemporalError::FromFFI(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn add(
        ret: *mut result_unique_ptr_Instant_TemporalError,
        this: *const Self,
        duration: *const crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration,
    ) {
        let mut result = temporal_rs_Instant_add(Self::AsFFI(this), crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration::AsFFI(duration));
        *ret = {
            if result.is_ok {
                result_unique_ptr_Instant_TemporalError::new_Ok__unique_ptr_Instant_ref(
                    &mut rt::scoped(Ok__unique_ptr_Instant::new(
                        &mut rt::scoped(unique_ptr_Instant::new_default_delete_Instant_0_Instant_ptr(Self::FromFFI(
                            *result.ok(),
                        )))
                        .0,
                    ))
                    .0,
                )
            } else {
                result_unique_ptr_Instant_TemporalError::new(&mut Err__TemporalError::new(
                    &mut temporal_rs_TemporalError::FromFFI(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn subtract(
        ret: *mut result_unique_ptr_Instant_TemporalError,
        this: *const Self,
        duration: *const crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration,
    ) {
        let mut result = temporal_rs_Instant_subtract(Self::AsFFI(this), crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration::AsFFI(duration));
        *ret = {
            if result.is_ok {
                result_unique_ptr_Instant_TemporalError::new_Ok__unique_ptr_Instant_ref(
                    &mut rt::scoped(Ok__unique_ptr_Instant::new(
                        &mut rt::scoped(unique_ptr_Instant::new_default_delete_Instant_0_Instant_ptr(Self::FromFFI(
                            *result.ok(),
                        )))
                        .0,
                    ))
                    .0,
                )
            } else {
                result_unique_ptr_Instant_TemporalError::new(&mut Err__TemporalError::new(
                    &mut temporal_rs_TemporalError::FromFFI(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn since(
        ret: *mut result_c981,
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
                result_c981::new_Ok__unique_ptr_Duration_ref(&mut rt::scoped(Ok__unique_ptr_Duration::new(&mut rt::scoped(unique_ptr_Duration::new_default_delete_Duration_0_Duration_ptr(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration::FromFFI(*result.ok()))).0)).0)
            } else {
                result_c981::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn until(
        ret: *mut result_c981,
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
                result_c981::new_Ok__unique_ptr_Duration_ref(&mut rt::scoped(Ok__unique_ptr_Duration::new(&mut rt::scoped(unique_ptr_Duration::new_default_delete_Duration_0_Duration_ptr(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration::FromFFI(*result.ok()))).0)).0)
            } else {
                result_c981::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn round(
        ret: *mut result_unique_ptr_Instant_TemporalError,
        this: *const Self,
        options: temporal_rs_RoundingOptions,
    ) {
        let mut result =
            temporal_rs_Instant_round(Self::AsFFI(this), temporal_rs_RoundingOptions::AsFFI(&raw const options));
        *ret = {
            if result.is_ok {
                result_unique_ptr_Instant_TemporalError::new_Ok__unique_ptr_Instant_ref(
                    &mut rt::scoped(Ok__unique_ptr_Instant::new(
                        &mut rt::scoped(unique_ptr_Instant::new_default_delete_Instant_0_Instant_ptr(Self::FromFFI(
                            *result.ok(),
                        )))
                        .0,
                    ))
                    .0,
                )
            } else {
                result_unique_ptr_Instant_TemporalError::new(&mut Err__TemporalError::new(
                    &mut temporal_rs_TemporalError::FromFFI(*result.err()),
                ))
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
        mut zone: optional_TimeZone,
        options: temporal_rs_ToStringRoundingOptions,
        p: *const Provider,
    ) {
        let mut output = rt::room!(string);
        string::ctor(&raw mut output);
        let _output = rt::guard(&raw mut output);
        let mut write = WriteFromString(&raw mut output);
        let result = temporal_rs_Instant_to_ixdtf_string_with_provider(
            Self::AsFFI(this),
            if __optional_storage_base_TimeZone::has_value(&raw const zone.base.base.base.base.base) {
                TimeZone_option {
                    ok: temporal_rs_TimeZone::AsFFI(optional_TimeZone::__Cr_value_16fcb(&raw mut zone)),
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
            rt::temp!(t_1, Ok__string);
            if result.is_ok {
                Ok__string::ctor(t_1.p(), &raw mut output);
                result_string_TemporalError::ctor(ret, t_1.live());
            } else {
                *ret = result_string_TemporalError::new(&mut Err__TemporalError::new(
                    &mut temporal_rs_TemporalError::FromFFI(result.err),
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn to_zoned_date_time_iso_with_provider(
        ret: *mut result_c9b7,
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
                result_c9b7::new_Ok__unique_ptr_ZonedDateTime_ref(&mut rt::scoped(Ok__unique_ptr_ZonedDateTime::new(&mut rt::scoped(unique_ptr_ZonedDateTime::new_default_delete_ZonedDateTime_0_ZonedDateTime_ptr(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime::FromFFI(*result.ok()))).0)).0)
            } else {
                result_c9b7::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn clone(this: *const Self) -> unique_ptr_Instant {
        let result = temporal_rs_Instant_clone(Self::AsFFI(this));
        unique_ptr_Instant::new_default_delete_Instant_0_Instant_ptr(Self::FromFFI(result))
    }

    #[inline]
    pub unsafe fn AsFFI(this: *const Self) -> *const crate::opaque::Instant { this as *const crate::opaque::Instant }

    #[inline]
    pub unsafe fn FromFFI(ptr: *mut crate::opaque::Instant) -> *mut Self { ptr as *mut Self }

    #[inline]
    pub unsafe fn op_delete(ptr: *mut rt::c_void) { temporal_rs_Instant_destroy(ptr as *mut crate::opaque::Instant); }
}
