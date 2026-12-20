// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ParsedDateTime.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ParsedDateTime.hpp

use crate::imports::{
    temporal_rs_ParsedDateTime_destroy, temporal_rs_ParsedDateTime_from_utf16, temporal_rs_ParsedDateTime_from_utf8,
};
use crate::lib::__memory::unique_ptr::unique_ptr_ParsedDateTime;
use crate::lib::__string::char_traits::{char_traits_i8, char_traits_u16};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{capi_TemporalError,
temporal_rs_TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatString16View,
DiplomatStringView, Err_, Ok_, result};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParsedDateTime {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ParsedDateTime_from_utf8_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_ParsedDateTime_from_utf8_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::ParsedDateTime {
        &raw const self.bytes as *mut *mut crate::opaque::ParsedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ParsedDateTime_from_utf16_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_ParsedDateTime_from_utf16_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::ParsedDateTime {
        &raw const self.bytes as *mut *mut crate::opaque::ParsedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

impl ParsedDateTime {
    #[inline]
    pub unsafe fn from_utf8(
        ret: *mut result<unique_ptr_ParsedDateTime, temporal_rs_TemporalError>,
        s: basic_string_view<i8, char_traits_i8>,
    ) {
        let mut result = temporal_rs_ParsedDateTime_from_utf8(DiplomatStringView { data: s.data(), len: s.size() });
        *ret = {
            if result.is_ok {
                <result<unique_ptr_ParsedDateTime, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_ParsedDateTime>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_ParsedDateTime::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_ParsedDateTime, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(&mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn from_utf16(
        ret: *mut result<unique_ptr_ParsedDateTime, temporal_rs_TemporalError>,
        s: basic_string_view<u16, char_traits_u16>,
    ) {
        let mut result = temporal_rs_ParsedDateTime_from_utf16(DiplomatString16View { data: s.data(), len: s.size() });
        *ret = {
            if result.is_ok {
                <result<unique_ptr_ParsedDateTime, temporal_rs_TemporalError>>::diplomat_new_T_640c7(
                    &mut rt::scoped(Ok_::<unique_ptr_ParsedDateTime>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_ParsedDateTime::new_165(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<unique_ptr_ParsedDateTime, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(&mut Err_::<temporal_rs_TemporalError>::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn AsFFI(this: *const Self) -> *const crate::opaque::ParsedDateTime {
        this as *const crate::opaque::ParsedDateTime
    }

    #[inline]
    pub unsafe fn FromFFI(ptr: *mut crate::opaque::ParsedDateTime) -> *mut Self { ptr as *mut Self }

    #[inline]
    pub unsafe fn op_delete(ptr: *mut rt::c_void) {
        temporal_rs_ParsedDateTime_destroy(ptr as *mut crate::opaque::ParsedDateTime);
    }
}
