// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ParsedDateTime.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ParsedDateTime.hpp

use crate::opaque;
use crate::imports::{
    temporal_rs_parsed_date_time_destroy, temporal_rs_parsed_date_time_from_utf16,
    temporal_rs_parsed_date_time_from_utf8,
};
use crate::lib::memory::UniquePtrParsedDateTime;
use crate::lib::string::{CharTraitsI8, CharTraitsU16};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{CapiTemporalError,
TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatString16View,
DiplomatStringView, Err, Ok, result};
use crate::src::objects::string_forwarding_table::OperatorDelete;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParsedDateTime {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsParsedDateTimeFromUtf8Result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsParsedDateTimeFromUtf8Result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::ParsedDateTime {
        &raw const self.bytes as *mut *mut opaque::ParsedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsParsedDateTimeFromUtf16Result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsParsedDateTimeFromUtf16Result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::ParsedDateTime {
        &raw const self.bytes as *mut *mut opaque::ParsedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

impl ParsedDateTime {
    #[inline]
    pub unsafe fn from_utf8(
        ret: *mut result<UniquePtrParsedDateTime, TemporalError>,
        s: basic_string_view<i8, CharTraitsI8>,
    ) {
        let mut result = temporal_rs_parsed_date_time_from_utf8(DiplomatStringView { data: s.data(), len: s.size() });
        *ret = {
            if result.is_ok {
                <result<UniquePtrParsedDateTime, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrParsedDateTime>::new(
                        &mut rt::scoped(UniquePtrParsedDateTime::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrParsedDateTime, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn from_utf16(
        ret: *mut result<UniquePtrParsedDateTime, TemporalError>,
        s: basic_string_view<u16, CharTraitsU16>,
    ) {
        let mut result =
            temporal_rs_parsed_date_time_from_utf16(DiplomatString16View { data: s.data(), len: s.size() });
        *ret = {
            if result.is_ok {
                <result<UniquePtrParsedDateTime, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrParsedDateTime>::new(
                        &mut rt::scoped(UniquePtrParsedDateTime::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrParsedDateTime, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn as_ffi(this: *const Self) -> *const opaque::ParsedDateTime { this as *const opaque::ParsedDateTime }

    #[inline]
    pub unsafe fn from_ffi(ptr: *mut opaque::ParsedDateTime) -> *mut Self { ptr as *mut Self }

    #[inline]
    pub unsafe fn operator_delete(ptr: *mut rt::c_void) {
        temporal_rs_parsed_date_time_destroy(ptr as *mut opaque::ParsedDateTime);
    }
}

impl OperatorDelete for ParsedDateTime {
    #[inline(always)]
    unsafe fn operator_delete(ptr: *mut rt::c_void) { ParsedDateTime::operator_delete(ptr) }
}
