// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/TimeZone.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/TimeZone.hpp

use crate::imports::{
    temporal_rs_TimeZone_identifier_with_provider, temporal_rs_TimeZone_try_from_identifier_str_with_provider,
    temporal_rs_TimeZone_try_from_offset_str, temporal_rs_TimeZone_try_from_str_with_provider,
    temporal_rs_TimeZone_utc_with_provider, temporal_rs_TimeZone_zero,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{capi_TemporalError,
temporal_rs_TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatStringView,
Err__TemporalError, Ok__TimeZone, Ok__string, WriteFromString, result_TimeZone_TemporalError, result_string_TemporalError};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct capi_TimeZone {
    pub offset_minutes: i16,
    pub resolved_id: usize,
    pub normalized_id: usize,
    pub is_iana_id: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeZone_option {
    pub ok: capi_TimeZone,
    pub is_ok: bool,
}

// *
// A type representing a time zone over FFI.
//
// It is not recommended to directly manipulate the fields of this type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_TimeZone {
    pub offset_minutes: i16,
    pub resolved_id: usize,
    pub normalized_id: usize,
    pub is_iana_id: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_TimeZone_try_from_identifier_str_with_provider_result {
    pub err: capi_TemporalError,
    pub is_ok: bool,
}

impl temporal_rs_TimeZone_try_from_identifier_str_with_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut capi_TimeZone { &raw const *self as *mut capi_TimeZone }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_TimeZone_try_from_offset_str_result {
    pub err: capi_TemporalError,
    pub is_ok: bool,
}

impl temporal_rs_TimeZone_try_from_offset_str_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut capi_TimeZone { &raw const *self as *mut capi_TimeZone }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_TimeZone_try_from_str_with_provider_result {
    pub err: capi_TemporalError,
    pub is_ok: bool,
}

impl temporal_rs_TimeZone_try_from_str_with_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut capi_TimeZone { &raw const *self as *mut capi_TimeZone }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_TimeZone_identifier_with_provider_result {
    pub err: capi_TemporalError,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_TimeZone_utc_with_provider_result {
    pub err: capi_TemporalError,
    pub is_ok: bool,
}

impl temporal_rs_TimeZone_utc_with_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut capi_TimeZone { &raw const *self as *mut capi_TimeZone }
}

impl temporal_rs_TimeZone {
    #[inline]
    pub unsafe fn try_from_identifier_str_with_provider(
        ident: string_view,
        p: *const Provider,
    ) -> result_TimeZone_TemporalError {
        let mut result = temporal_rs_TimeZone_try_from_identifier_str_with_provider(
            DiplomatStringView { data: ident.__Cr_data_const_6cc5d(), len: ident.__Cr_size_const_ed89c() },
            Provider::AsFFI(p),
        );
        if result.is_ok {
            result_TimeZone_TemporalError::new(&mut Ok__TimeZone::new(&mut Self::FromFFI(*result.ok())))
        } else {
            result_TimeZone_TemporalError::new_Err__TemporalError_ref(&mut Err__TemporalError::new(
                &mut temporal_rs_TemporalError::FromFFI(result.err),
            ))
        }
    }

    #[inline]
    pub unsafe fn try_from_offset_str(ident: string_view) -> result_TimeZone_TemporalError {
        let mut result = temporal_rs_TimeZone_try_from_offset_str(DiplomatStringView {
            data: ident.__Cr_data_const_6cc5d(),
            len: ident.__Cr_size_const_ed89c(),
        });
        if result.is_ok {
            result_TimeZone_TemporalError::new(&mut Ok__TimeZone::new(&mut Self::FromFFI(*result.ok())))
        } else {
            result_TimeZone_TemporalError::new_Err__TemporalError_ref(&mut Err__TemporalError::new(
                &mut temporal_rs_TemporalError::FromFFI(result.err),
            ))
        }
    }

    #[inline]
    pub unsafe fn try_from_str_with_provider(ident: string_view, p: *const Provider) -> result_TimeZone_TemporalError {
        let mut result = temporal_rs_TimeZone_try_from_str_with_provider(
            DiplomatStringView { data: ident.__Cr_data_const_6cc5d(), len: ident.__Cr_size_const_ed89c() },
            Provider::AsFFI(p),
        );
        if result.is_ok {
            result_TimeZone_TemporalError::new(&mut Ok__TimeZone::new(&mut Self::FromFFI(*result.ok())))
        } else {
            result_TimeZone_TemporalError::new_Err__TemporalError_ref(&mut Err__TemporalError::new(
                &mut temporal_rs_TemporalError::FromFFI(result.err),
            ))
        }
    }

    #[inline]
    pub unsafe fn identifier_with_provider(
        ret: *mut result_string_TemporalError,
        this: *const Self,
        p: *const Provider,
    ) {
        let mut output = rt::room!(string);
        string::ctor(&raw mut output);
        let _output = rt::guard(&raw mut output);
        let mut write = WriteFromString(&raw mut output);
        let result =
            temporal_rs_TimeZone_identifier_with_provider(Self::AsFFI(this), Provider::AsFFI(p), &raw mut write);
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
    pub unsafe fn utc_with_provider(p: *const Provider) -> result_TimeZone_TemporalError {
        let mut result = temporal_rs_TimeZone_utc_with_provider(Provider::AsFFI(p));
        if result.is_ok {
            result_TimeZone_TemporalError::new(&mut Ok__TimeZone::new(&mut Self::FromFFI(*result.ok())))
        } else {
            result_TimeZone_TemporalError::new_Err__TemporalError_ref(&mut Err__TemporalError::new(
                &mut temporal_rs_TemporalError::FromFFI(result.err),
            ))
        }
    }

    #[inline]
    pub unsafe fn zero() -> Self {
        let result = temporal_rs_TimeZone_zero();
        Self::FromFFI(result)
    }

    #[inline]
    pub unsafe fn AsFFI(this: *const Self) -> capi_TimeZone {
        capi_TimeZone {
            offset_minutes: (*this).offset_minutes,
            resolved_id: (*this).resolved_id,
            normalized_id: (*this).normalized_id,
            is_iana_id: (*this).is_iana_id,
        }
    }

    #[inline]
    pub unsafe fn FromFFI(c_struct: capi_TimeZone) -> Self {
        Self {
            offset_minutes: c_struct.offset_minutes,
            resolved_id: c_struct.resolved_id,
            normalized_id: c_struct.normalized_id,
            is_iana_id: c_struct.is_iana_id,
        }
    }
}
