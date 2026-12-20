// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/TimeZone.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/TimeZone.hpp

use crate::imports::{
    temporal_rs_TimeZone_identifier_with_provider, temporal_rs_TimeZone_try_from_identifier_str_with_provider,
    temporal_rs_TimeZone_try_from_offset_str, temporal_rs_TimeZone_try_from_str_with_provider,
    temporal_rs_TimeZone_utc_with_provider, temporal_rs_TimeZone_zero,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{capi_TemporalError,
temporal_rs_TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatStringView,
Err_, Ok_, WriteFromString, result_TimeZone_TemporalError, result_string_TemporalError};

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

/// *
/// A type representing a time zone over FFI.
///
/// It is not recommended to directly manipulate the fields of this type.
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
    pub unsafe fn ok(&self) -> *mut capi_TimeZone { &raw const self.err as *mut capi_TimeZone }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_TimeZone_try_from_offset_str_result {
    pub err: capi_TemporalError,
    pub is_ok: bool,
}

impl temporal_rs_TimeZone_try_from_offset_str_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut capi_TimeZone { &raw const self.err as *mut capi_TimeZone }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_TimeZone_try_from_str_with_provider_result {
    pub err: capi_TemporalError,
    pub is_ok: bool,
}

impl temporal_rs_TimeZone_try_from_str_with_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut capi_TimeZone { &raw const self.err as *mut capi_TimeZone }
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
    pub unsafe fn ok(&self) -> *mut capi_TimeZone { &raw const self.err as *mut capi_TimeZone }
}

impl temporal_rs_TimeZone {
    #[inline]
    pub unsafe fn try_from_identifier_str_with_provider(
        ident: basic_string_view<i8, char_traits_i8>,
        p: *const Provider,
    ) -> result_TimeZone_TemporalError {
        let mut result = temporal_rs_TimeZone_try_from_identifier_str_with_provider(
            DiplomatStringView { data: ident.data(), len: ident.size() },
            Provider::AsFFI(p),
        );
        if result.is_ok {
            result_TimeZone_TemporalError::new_Ok__TimeZone_ref(&mut Ok_::<Self>::new_TimeZone_ref(&mut Self::FromFFI(
                *result.ok(),
            )))
        } else {
            result_TimeZone_TemporalError::diplomat_new_Err__TemporalError_ref_48ed9(&mut Err_::<
                temporal_rs_TemporalError,
            >::new(
                &mut temporal_rs_TemporalError::FromFFI(result.err),
            ))
        }
    }

    #[inline]
    pub unsafe fn try_from_offset_str(ident: basic_string_view<i8, char_traits_i8>) -> result_TimeZone_TemporalError {
        let mut result =
            temporal_rs_TimeZone_try_from_offset_str(DiplomatStringView { data: ident.data(), len: ident.size() });
        if result.is_ok {
            result_TimeZone_TemporalError::new_Ok__TimeZone_ref(&mut Ok_::<Self>::new_TimeZone_ref(&mut Self::FromFFI(
                *result.ok(),
            )))
        } else {
            result_TimeZone_TemporalError::diplomat_new_Err__TemporalError_ref_48ed9(&mut Err_::<
                temporal_rs_TemporalError,
            >::new(
                &mut temporal_rs_TemporalError::FromFFI(result.err),
            ))
        }
    }

    #[inline]
    pub unsafe fn try_from_str_with_provider(
        ident: basic_string_view<i8, char_traits_i8>,
        p: *const Provider,
    ) -> result_TimeZone_TemporalError {
        let mut result = temporal_rs_TimeZone_try_from_str_with_provider(
            DiplomatStringView { data: ident.data(), len: ident.size() },
            Provider::AsFFI(p),
        );
        if result.is_ok {
            result_TimeZone_TemporalError::new_Ok__TimeZone_ref(&mut Ok_::<Self>::new_TimeZone_ref(&mut Self::FromFFI(
                *result.ok(),
            )))
        } else {
            result_TimeZone_TemporalError::diplomat_new_Err__TemporalError_ref_48ed9(&mut Err_::<
                temporal_rs_TemporalError,
            >::new(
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
        rt::local!(output, basic_string<i8>);
        <basic_string<i8>>::ctor(output);
        let _output = rt::guard(output);
        let mut write = WriteFromString(output);
        let result =
            temporal_rs_TimeZone_identifier_with_provider(Self::AsFFI(this), Provider::AsFFI(p), &raw mut write);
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
    pub unsafe fn utc_with_provider(p: *const Provider) -> result_TimeZone_TemporalError {
        let mut result = temporal_rs_TimeZone_utc_with_provider(Provider::AsFFI(p));
        if result.is_ok {
            result_TimeZone_TemporalError::new_Ok__TimeZone_ref(&mut Ok_::<Self>::new_TimeZone_ref(&mut Self::FromFFI(
                *result.ok(),
            )))
        } else {
            result_TimeZone_TemporalError::diplomat_new_Err__TemporalError_ref_48ed9(&mut Err_::<
                temporal_rs_TemporalError,
            >::new(
                &mut temporal_rs_TemporalError::FromFFI(result.err),
            ))
        }
    }

    /// *
    /// Create a TimeZone that represents +00:00
    ///
    /// This is the only way to infallibly make a TimeZone without compiled_data,
    /// and can be used as a fallback.
    #[inline]
    pub unsafe fn zero() -> Self {
        let result = temporal_rs_TimeZone_zero();
        Self::FromFFI(result)
    }

    #[inline]
    pub unsafe fn AsFFI(this: *const Self) -> capi_TimeZone {
        // .offset_minutes =
        // .resolved_id =
        // .normalized_id =
        // .is_iana_id =
        capi_TimeZone {
            offset_minutes: (*this).offset_minutes,
            resolved_id: (*this).resolved_id,
            normalized_id: (*this).normalized_id,
            is_iana_id: (*this).is_iana_id,
        }
    }

    #[inline]
    pub unsafe fn FromFFI(c_struct: capi_TimeZone) -> Self {
        // .offset_minutes =
        // .resolved_id =
        // .normalized_id =
        // .is_iana_id =
        Self {
            offset_minutes: c_struct.offset_minutes,
            resolved_id: c_struct.resolved_id,
            normalized_id: c_struct.normalized_id,
            is_iana_id: c_struct.is_iana_id,
        }
    }
}
