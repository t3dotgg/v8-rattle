// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ParsedDate.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ParsedDate.hpp

use crate::opaque;
use crate::imports::{
    temporal_rs_parsed_date_destroy, temporal_rs_parsed_date_from_utf16, temporal_rs_parsed_date_from_utf8,
    temporal_rs_parsed_date_month_day_from_utf16, temporal_rs_parsed_date_month_day_from_utf8,
    temporal_rs_parsed_date_year_month_from_utf16, temporal_rs_parsed_date_year_month_from_utf8,
};
use crate::lib::memory::{OperatorDelete, default_delete, unique_ptr};
use crate::lib::string_view::{string_view, u16string_view};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{CapiTemporalError,
TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatString16View,
DiplomatStringView, Err, Ok, ResultParsedDate};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParsedDate {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsParsedDateFromUtf8Result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsParsedDateFromUtf8Result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::ParsedDate>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::ParsedDate>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsParsedDateFromUtf16Result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsParsedDateFromUtf16Result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::ParsedDate>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::ParsedDate>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsParsedDateYearMonthFromUtf8Result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsParsedDateYearMonthFromUtf8Result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::ParsedDate>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::ParsedDate>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsParsedDateYearMonthFromUtf16Result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsParsedDateYearMonthFromUtf16Result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::ParsedDate>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::ParsedDate>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsParsedDateMonthDayFromUtf8Result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsParsedDateMonthDayFromUtf8Result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::ParsedDate>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::ParsedDate>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsParsedDateMonthDayFromUtf16Result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsParsedDateMonthDayFromUtf16Result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<Ptr<opaque::ParsedDate>> {
        Ptr::new(&raw const self.bytes as *mut Ptr<opaque::ParsedDate>)
    }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

impl ParsedDate {
    #[inline]
    pub unsafe fn from_utf8(ret: Ptr<ResultParsedDate>, s: string_view) {
        let result: TemporalRsParsedDateFromUtf8Result =
            rt::same_bytes(temporal_rs_parsed_date_from_utf8(rt::same_bytes(DiplomatStringView {
                data: s.data(),
                len: s.size(),
            })));
        *ret.m() = {
            if result.is_ok {
                ResultParsedDate::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultParsedDate::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn from_utf16(ret: Ptr<ResultParsedDate>, s: u16string_view) {
        let result: TemporalRsParsedDateFromUtf16Result =
            rt::same_bytes(temporal_rs_parsed_date_from_utf16(rt::same_bytes(DiplomatString16View {
                data: s.data(),
                len: s.size(),
            })));
        *ret.m() = {
            if result.is_ok {
                ResultParsedDate::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultParsedDate::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn year_month_from_utf8(ret: Ptr<ResultParsedDate>, s: string_view) {
        let result: TemporalRsParsedDateYearMonthFromUtf8Result =
            rt::same_bytes(temporal_rs_parsed_date_year_month_from_utf8(rt::same_bytes(DiplomatStringView {
                data: s.data(),
                len: s.size(),
            })));
        *ret.m() = {
            if result.is_ok {
                ResultParsedDate::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultParsedDate::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn year_month_from_utf16(ret: Ptr<ResultParsedDate>, s: u16string_view) {
        let result: TemporalRsParsedDateYearMonthFromUtf16Result =
            rt::same_bytes(temporal_rs_parsed_date_year_month_from_utf16(rt::same_bytes(DiplomatString16View {
                data: s.data(),
                len: s.size(),
            })));
        *ret.m() = {
            if result.is_ok {
                ResultParsedDate::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultParsedDate::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn month_day_from_utf8(ret: Ptr<ResultParsedDate>, s: string_view) {
        let result: TemporalRsParsedDateMonthDayFromUtf8Result =
            rt::same_bytes(temporal_rs_parsed_date_month_day_from_utf8(rt::same_bytes(DiplomatStringView {
                data: s.data(),
                len: s.size(),
            })));
        *ret.m() = {
            if result.is_ok {
                ResultParsedDate::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultParsedDate::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn month_day_from_utf16(ret: Ptr<ResultParsedDate>, s: u16string_view) {
        let result: TemporalRsParsedDateMonthDayFromUtf16Result =
            rt::same_bytes(temporal_rs_parsed_date_month_day_from_utf16(rt::same_bytes(DiplomatString16View {
                data: s.data(),
                len: s.size(),
            })));
        *ret.m() = {
            if result.is_ok {
                ResultParsedDate::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(
                            *result.ok(),
                        )))
                        .0,
                    )))
                    .0,
                ))
            } else {
                ResultParsedDate::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn as_ffi(&self) -> Ptr<opaque::ParsedDate> { self.p().cast() }

    #[inline]
    pub unsafe fn from_ffi(ptr: Ptr<opaque::ParsedDate>) -> Ptr<Self> { ptr.cast() }

    #[inline]
    pub unsafe fn operator_delete(ptr: Ptr<rt::c_void>) {
        temporal_rs_parsed_date_destroy(ptr.raw() as *mut opaque::ParsedDate);
    }
}

rt::forward!(ParsedDate as OperatorDelete: operator_delete(ptr: Ptr<rt::c_void>) = Self::operator_delete);
