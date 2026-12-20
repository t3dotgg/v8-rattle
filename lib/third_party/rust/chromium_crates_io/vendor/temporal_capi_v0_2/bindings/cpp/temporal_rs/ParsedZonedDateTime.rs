// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ParsedZonedDateTime.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ParsedZonedDateTime.hpp

use crate::imports::{
    temporal_rs_ParsedZonedDateTime_destroy, temporal_rs_ParsedZonedDateTime_from_utf16_with_provider,
    temporal_rs_ParsedZonedDateTime_from_utf8_with_provider,
};
use crate::lib::string_view::string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{capi_TemporalError,
temporal_rs_TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatString16View,
DiplomatStringView, Err__TemporalError, Ok__unique_ptr_ParsedZonedDateTime, result_03af};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_ParsedZonedDateTime;
use crate::src::copies::lib::string_view::u16string_view;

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
        &raw const *self as *mut *mut crate::opaque::ParsedZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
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
        &raw const *self as *mut *mut crate::opaque::ParsedZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

impl ParsedZonedDateTime {
    #[inline]
    pub unsafe fn from_utf8_with_provider(ret: *mut result_03af, s: string_view, p: *const Provider) {
        let mut result = temporal_rs_ParsedZonedDateTime_from_utf8_with_provider(
            DiplomatStringView { data: s.__Cr_data_const_6cc5d(), len: s.__Cr_size_const_ed89c() },
            Provider::AsFFI(p),
        );
        *ret = {
            if result.is_ok {
                result_03af::new_Ok__unique_ptr_ParsedZonedDateTime_ref(
                    &mut rt::scoped(Ok__unique_ptr_ParsedZonedDateTime::new(
                        &mut rt::scoped(unique_ptr_ParsedZonedDateTime::new_988b(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                result_03af::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn from_utf16_with_provider(ret: *mut result_03af, s: u16string_view, p: *const Provider) {
        let mut result = temporal_rs_ParsedZonedDateTime_from_utf16_with_provider(
            DiplomatString16View { data: s.data(), len: s.size() },
            Provider::AsFFI(p),
        );
        *ret = {
            if result.is_ok {
                result_03af::new_Ok__unique_ptr_ParsedZonedDateTime_ref(
                    &mut rt::scoped(Ok__unique_ptr_ParsedZonedDateTime::new(
                        &mut rt::scoped(unique_ptr_ParsedZonedDateTime::new_988b(Self::FromFFI(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                result_03af::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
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
