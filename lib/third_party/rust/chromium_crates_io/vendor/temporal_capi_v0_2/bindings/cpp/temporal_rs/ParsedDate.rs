// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ParsedDate.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ParsedDate.hpp

use crate::imports::{
    temporal_rs_ParsedDate_destroy, temporal_rs_ParsedDate_from_utf16, temporal_rs_ParsedDate_from_utf8,
    temporal_rs_ParsedDate_month_day_from_utf16, temporal_rs_ParsedDate_month_day_from_utf8,
    temporal_rs_ParsedDate_year_month_from_utf16, temporal_rs_ParsedDate_year_month_from_utf8,
};
use crate::lib::string_view::string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{capi_TemporalError,
temporal_rs_TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatString16View,
DiplomatStringView, Err__TemporalError, Ok__unique_ptr_ParsedDate, result_d01c};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_ParsedDate;
use crate::src::copies::lib::string_view::u16string_view;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParsedDate {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ParsedDate_from_utf8_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_ParsedDate_from_utf8_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::ParsedDate {
        &raw const *self as *mut *mut crate::opaque::ParsedDate
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ParsedDate_from_utf16_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_ParsedDate_from_utf16_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::ParsedDate {
        &raw const *self as *mut *mut crate::opaque::ParsedDate
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ParsedDate_year_month_from_utf8_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_ParsedDate_year_month_from_utf8_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::ParsedDate {
        &raw const *self as *mut *mut crate::opaque::ParsedDate
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ParsedDate_year_month_from_utf16_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_ParsedDate_year_month_from_utf16_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::ParsedDate {
        &raw const *self as *mut *mut crate::opaque::ParsedDate
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ParsedDate_month_day_from_utf8_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_ParsedDate_month_day_from_utf8_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::ParsedDate {
        &raw const *self as *mut *mut crate::opaque::ParsedDate
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ParsedDate_month_day_from_utf16_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_ParsedDate_month_day_from_utf16_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut crate::opaque::ParsedDate {
        &raw const *self as *mut *mut crate::opaque::ParsedDate
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const *self as *mut capi_TemporalError }
}

impl ParsedDate {
    #[inline]
    pub unsafe fn from_utf8(ret: *mut result_d01c, s: string_view) {
        let mut result = temporal_rs_ParsedDate_from_utf8(DiplomatStringView {
            data: s.__Cr_data_const_6cc5d(),
            len: s.__Cr_size_const_ed89c(),
        });
        *ret = {
            if result.is_ok {
                result_d01c::new_Ok__unique_ptr_ParsedDate_ref(
                    &mut rt::scoped(Ok__unique_ptr_ParsedDate::new(
                        &mut rt::scoped(unique_ptr_ParsedDate::new_default_delete_ParsedDate_0_ParsedDate_ptr(
                            Self::FromFFI(*result.ok()),
                        ))
                        .0,
                    ))
                    .0,
                )
            } else {
                result_d01c::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn from_utf16(ret: *mut result_d01c, s: u16string_view) {
        let mut result = temporal_rs_ParsedDate_from_utf16(DiplomatString16View { data: s.data(), len: s.size() });
        *ret = {
            if result.is_ok {
                result_d01c::new_Ok__unique_ptr_ParsedDate_ref(
                    &mut rt::scoped(Ok__unique_ptr_ParsedDate::new(
                        &mut rt::scoped(unique_ptr_ParsedDate::new_default_delete_ParsedDate_0_ParsedDate_ptr(
                            Self::FromFFI(*result.ok()),
                        ))
                        .0,
                    ))
                    .0,
                )
            } else {
                result_d01c::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn year_month_from_utf8(ret: *mut result_d01c, s: string_view) {
        let mut result = temporal_rs_ParsedDate_year_month_from_utf8(DiplomatStringView {
            data: s.__Cr_data_const_6cc5d(),
            len: s.__Cr_size_const_ed89c(),
        });
        *ret = {
            if result.is_ok {
                result_d01c::new_Ok__unique_ptr_ParsedDate_ref(
                    &mut rt::scoped(Ok__unique_ptr_ParsedDate::new(
                        &mut rt::scoped(unique_ptr_ParsedDate::new_default_delete_ParsedDate_0_ParsedDate_ptr(
                            Self::FromFFI(*result.ok()),
                        ))
                        .0,
                    ))
                    .0,
                )
            } else {
                result_d01c::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn year_month_from_utf16(ret: *mut result_d01c, s: u16string_view) {
        let mut result =
            temporal_rs_ParsedDate_year_month_from_utf16(DiplomatString16View { data: s.data(), len: s.size() });
        *ret = {
            if result.is_ok {
                result_d01c::new_Ok__unique_ptr_ParsedDate_ref(
                    &mut rt::scoped(Ok__unique_ptr_ParsedDate::new(
                        &mut rt::scoped(unique_ptr_ParsedDate::new_default_delete_ParsedDate_0_ParsedDate_ptr(
                            Self::FromFFI(*result.ok()),
                        ))
                        .0,
                    ))
                    .0,
                )
            } else {
                result_d01c::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn month_day_from_utf8(ret: *mut result_d01c, s: string_view) {
        let mut result = temporal_rs_ParsedDate_month_day_from_utf8(DiplomatStringView {
            data: s.__Cr_data_const_6cc5d(),
            len: s.__Cr_size_const_ed89c(),
        });
        *ret = {
            if result.is_ok {
                result_d01c::new_Ok__unique_ptr_ParsedDate_ref(
                    &mut rt::scoped(Ok__unique_ptr_ParsedDate::new(
                        &mut rt::scoped(unique_ptr_ParsedDate::new_default_delete_ParsedDate_0_ParsedDate_ptr(
                            Self::FromFFI(*result.ok()),
                        ))
                        .0,
                    ))
                    .0,
                )
            } else {
                result_d01c::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn month_day_from_utf16(ret: *mut result_d01c, s: u16string_view) {
        let mut result =
            temporal_rs_ParsedDate_month_day_from_utf16(DiplomatString16View { data: s.data(), len: s.size() });
        *ret = {
            if result.is_ok {
                result_d01c::new_Ok__unique_ptr_ParsedDate_ref(
                    &mut rt::scoped(Ok__unique_ptr_ParsedDate::new(
                        &mut rt::scoped(unique_ptr_ParsedDate::new_default_delete_ParsedDate_0_ParsedDate_ptr(
                            Self::FromFFI(*result.ok()),
                        ))
                        .0,
                    ))
                    .0,
                )
            } else {
                result_d01c::new(&mut Err__TemporalError::new(&mut temporal_rs_TemporalError::FromFFI(*result.err())))
            }
        };
    }

    #[inline]
    pub unsafe fn AsFFI(this: *const Self) -> *const crate::opaque::ParsedDate {
        this as *const crate::opaque::ParsedDate
    }

    #[inline]
    pub unsafe fn FromFFI(ptr: *mut crate::opaque::ParsedDate) -> *mut Self { ptr as *mut Self }

    #[inline]
    pub unsafe fn op_delete(ptr: *mut rt::c_void) {
        temporal_rs_ParsedDate_destroy(ptr as *mut crate::opaque::ParsedDate);
    }
}
