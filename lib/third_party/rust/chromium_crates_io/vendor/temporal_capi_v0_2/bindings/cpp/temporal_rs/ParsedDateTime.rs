// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ParsedDateTime.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ParsedDateTime.hpp

use crate::opaque;
use crate::imports::{
    temporal_rs_parsed_date_time_destroy, temporal_rs_parsed_date_time_from_utf16,
    temporal_rs_parsed_date_time_from_utf8,
};
use crate::lib::memory::{OperatorDelete, default_delete, unique_ptr};
use crate::lib::string_view::{string_view, u16string_view};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{CapiTemporalError,
TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatString16View,
DiplomatStringView, Err, Ok, ResultParsedDateTime};
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::ParsedDateTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::ParsedDateTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsParsedDateTimeFromUtf16Result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsParsedDateTimeFromUtf16Result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::ParsedDateTime>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::ParsedDateTime>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

impl ParsedDateTime {
    #[inline]
    pub unsafe fn from_utf8(ret: Ptr<ResultParsedDateTime>, s: string_view) {
        let result: TemporalRsParsedDateTimeFromUtf8Result =
            rt::same_bytes(temporal_rs_parsed_date_time_from_utf8(rt::same_bytes(DiplomatStringView {
                data: s.data(),
                len: s.size(),
            })));
        *ret.m() = {
            if result.is_ok {
                ResultParsedDateTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultParsedDateTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn from_utf16(ret: Ptr<ResultParsedDateTime>, s: u16string_view) {
        let result: TemporalRsParsedDateTimeFromUtf16Result =
            rt::same_bytes(temporal_rs_parsed_date_time_from_utf16(rt::same_bytes(DiplomatString16View {
                data: s.data(),
                len: s.size(),
            })));
        *ret.m() = {
            if result.is_ok {
                ResultParsedDateTime::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultParsedDateTime::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn as_ffi(&self) -> Ptr<opaque::ParsedDateTime> { self.p().cast() }

    #[inline]
    pub unsafe fn from_ffi(ptr: Ptr<opaque::ParsedDateTime>) -> Ptr<Self> { ptr.cast() }

    #[inline]
    pub unsafe fn operator_delete(ptr: Ptr<rt::c_void>) {
        temporal_rs_parsed_date_time_destroy(ptr.raw() as *mut opaque::ParsedDateTime);
    }
}

rt::forward!(ParsedDateTime as OperatorDelete: operator_delete(ptr: Ptr<rt::c_void>) = Self::operator_delete);
