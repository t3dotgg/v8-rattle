// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ParsedDateTime.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ParsedDateTime.hpp

use crate::imports::{
    temporal_rs_ParsedDateTime_destroy, temporal_rs_ParsedDateTime_from_utf16, temporal_rs_ParsedDateTime_from_utf8,
};
use crate::lib::string_view::string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{capi_TemporalError,
temporal_rs_TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatString16View,
DiplomatStringView, Err__TemporalError, Ok__unique_ptr_ParsedDateTime, result_a482};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_ParsedDateTime;
use crate::src::copies::lib::string_view::u16string_view;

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
        &raw const *self as *mut *mut crate::opaque::ParsedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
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
        &raw const *self as *mut *mut crate::opaque::ParsedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

impl ParsedDateTime {
    #[inline]
    pub unsafe fn from_utf8(ret: *mut result_a482, s: string_view) {
        let mut result = temporal_rs_ParsedDateTime_from_utf8(DiplomatStringView {
            data: s.__Cr_data_const_6cc5d(),
            len: s.__Cr_size_const_ed89c(),
        });
        *ret = {
            if result.is_ok {
                result_a482::new_Ok__unique_ptr_ParsedDateTime_ref(
                    &mut rt::scoped(Ok__unique_ptr_ParsedDateTime::new(
                        &mut rt::scoped(
                            unique_ptr_ParsedDateTime::new_default_delete_ParsedDateTime_0_ParsedDateTime_ptr(
                                Self::FromFFI(*result.ok()),
                            ),
                        )
                        .0,
                    ))
                    .0,
                )
            } else {
                result_a482::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn from_utf16(ret: *mut result_a482, s: u16string_view) {
        let mut result = temporal_rs_ParsedDateTime_from_utf16(DiplomatString16View { data: s.data(), len: s.size() });
        *ret = {
            if result.is_ok {
                result_a482::new_Ok__unique_ptr_ParsedDateTime_ref(
                    &mut rt::scoped(Ok__unique_ptr_ParsedDateTime::new(
                        &mut rt::scoped(
                            unique_ptr_ParsedDateTime::new_default_delete_ParsedDateTime_0_ParsedDateTime_ptr(
                                Self::FromFFI(*result.ok()),
                            ),
                        )
                        .0,
                    ))
                    .0,
                )
            } else {
                result_a482::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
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
