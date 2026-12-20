// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ParsedZonedDateTime.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ParsedZonedDateTime.hpp

use crate::imports::{
    temporal_rs_ParsedZonedDateTime_destroy, temporal_rs_ParsedZonedDateTime_from_utf16_with_provider,
    temporal_rs_ParsedZonedDateTime_from_utf8_with_provider,
};
use crate::lib::__memory::unique_ptr::unique_ptr_ParsedZonedDateTime;
use crate::lib::__string::char_traits::{char_traits_i8, char_traits_u16};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{capi_TemporalError,
temporal_rs_TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatString16View,
DiplomatStringView, Err_, Ok_, result};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParsedZonedDateTime {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ParsedZonedDateTime_from_utf8_with_provider_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_ParsedZonedDateTime_from_utf8_with_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::ParsedZonedDateTime {
        &raw const self.bytes as *mut *mut crate::opaque::ParsedZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ParsedZonedDateTime_from_utf16_with_provider_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_ParsedZonedDateTime_from_utf16_with_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::ParsedZonedDateTime {
        &raw const self.bytes as *mut *mut crate::opaque::ParsedZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

impl ParsedZonedDateTime {
    #[inline]
    pub unsafe fn from_utf8_with_provider(
        ret: *mut result<unique_ptr_ParsedZonedDateTime, temporal_rs_TemporalError>,
        s: basic_string_view<i8, char_traits_i8>,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_ParsedZonedDateTime_from_utf8_with_provider(
            DiplomatStringView { data: s.data(), len: s.size() },
            Provider::AsFFI(p),
        );
        *ret = {
            if result.is_ok {
                <result<unique_ptr_ParsedZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_ParsedZonedDateTime>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_ParsedZonedDateTime::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_ParsedZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(&mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn from_utf16_with_provider(
        ret: *mut result<unique_ptr_ParsedZonedDateTime, temporal_rs_TemporalError>,
        s: basic_string_view<u16, char_traits_u16>,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_ParsedZonedDateTime_from_utf16_with_provider(
            DiplomatString16View { data: s.data(), len: s.size() },
            Provider::AsFFI(p),
        );
        *ret = {
            if result.is_ok {
                <result<unique_ptr_ParsedZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_ParsedZonedDateTime>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_ParsedZonedDateTime::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_ParsedZonedDateTime, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(&mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn AsFFI(this: *const Self) -> *const crate::opaque::ParsedZonedDateTime {
        this as *const crate::opaque::ParsedZonedDateTime
    }

    #[inline]
    pub unsafe fn FromFFI(ptr: *mut crate::opaque::ParsedZonedDateTime) -> *mut Self { ptr as *mut Self }

    #[inline]
    pub unsafe fn op_delete(ptr: *mut rt::c_void) {
        temporal_rs_ParsedZonedDateTime_destroy(ptr as *mut crate::opaque::ParsedZonedDateTime);
    }
}
