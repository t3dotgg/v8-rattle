// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ParsedZonedDateTime.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ParsedZonedDateTime.hpp

use crate::opaque;
use crate::imports::{
    temporal_rs_parsed_zoned_date_time_destroy, temporal_rs_parsed_zoned_date_time_from_utf16_with_provider,
    temporal_rs_parsed_zoned_date_time_from_utf8_with_provider,
};
use crate::lib::memory::{OperatorDelete, default_delete, unique_ptr};
use crate::lib::string_view::{string_view, u16string_view};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{CapiTemporalError,
TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatString16View,
DiplomatStringView, Err, Ok, ResultParsedZonedDateTime};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParsedZonedDateTime {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsParsedZonedDateTimeFromUtf8WithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsParsedZonedDateTimeFromUtf8WithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::ParsedZonedDateTime {
        &raw const self.bytes as *mut *mut opaque::ParsedZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsParsedZonedDateTimeFromUtf16WithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsParsedZonedDateTimeFromUtf16WithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::ParsedZonedDateTime {
        &raw const self.bytes as *mut *mut opaque::ParsedZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

impl ParsedZonedDateTime {
    #[inline]
    pub unsafe fn from_utf8_with_provider(ret: *mut ResultParsedZonedDateTime, s: string_view, p: *const Provider) {
        let mut result = temporal_rs_parsed_zoned_date_time_from_utf8_with_provider(
            DiplomatStringView { data: s.data(), len: s.size() },
            Provider::as_ffi(p),
        );
        *ret = {
            if result.is_ok {
                ResultParsedZonedDateTime::new(
                    &mut rt::scoped(Ok::new(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    ))
                    .0,
                )
            } else {
                ResultParsedZonedDateTime::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(
                    *result.err(),
                )))
            }
        };
    }

    #[inline]
    pub unsafe fn from_utf16_with_provider(ret: *mut ResultParsedZonedDateTime, s: u16string_view, p: *const Provider) {
        let mut result = temporal_rs_parsed_zoned_date_time_from_utf16_with_provider(
            DiplomatString16View { data: s.data(), len: s.size() },
            Provider::as_ffi(p),
        );
        *ret = {
            if result.is_ok {
                ResultParsedZonedDateTime::new(
                    &mut rt::scoped(Ok::new(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    ))
                    .0,
                )
            } else {
                ResultParsedZonedDateTime::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(
                    *result.err(),
                )))
            }
        };
    }

    #[inline]
    pub unsafe fn as_ffi(this: *const Self) -> *const opaque::ParsedZonedDateTime {
        this as *const opaque::ParsedZonedDateTime
    }

    #[inline]
    pub unsafe fn from_ffi(ptr: *mut opaque::ParsedZonedDateTime) -> *mut Self { ptr as *mut Self }

    #[inline]
    pub unsafe fn operator_delete(ptr: *mut rt::c_void) {
        temporal_rs_parsed_zoned_date_time_destroy(ptr as *mut opaque::ParsedZonedDateTime);
    }
}

rt::forward!(ParsedZonedDateTime as OperatorDelete: operator_delete(ptr: *mut rt::c_void) = Self::operator_delete);
