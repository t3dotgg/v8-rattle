// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ParsedDate.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ParsedDate.hpp

use crate::opaque;
use crate::imports::{
    temporal_rs_parsed_date_destroy, temporal_rs_parsed_date_from_utf16, temporal_rs_parsed_date_from_utf8,
    temporal_rs_parsed_date_month_day_from_utf16, temporal_rs_parsed_date_month_day_from_utf8,
    temporal_rs_parsed_date_year_month_from_utf16, temporal_rs_parsed_date_year_month_from_utf8,
};
use crate::lib::memory::UniquePtrParsedDate;
use crate::lib::string::{CharTraitsI8, CharTraitsU16};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{CapiTemporalError,
TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatString16View,
DiplomatStringView, Err, Ok, result};
use crate::src::objects::string_forwarding_table::OperatorDelete;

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
    pub unsafe fn ok(&self) -> *mut *mut opaque::ParsedDate { &raw const self.bytes as *mut *mut opaque::ParsedDate }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsParsedDateFromUtf16Result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsParsedDateFromUtf16Result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::ParsedDate { &raw const self.bytes as *mut *mut opaque::ParsedDate }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsParsedDateYearMonthFromUtf8Result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsParsedDateYearMonthFromUtf8Result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::ParsedDate { &raw const self.bytes as *mut *mut opaque::ParsedDate }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsParsedDateYearMonthFromUtf16Result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsParsedDateYearMonthFromUtf16Result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::ParsedDate { &raw const self.bytes as *mut *mut opaque::ParsedDate }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsParsedDateMonthDayFromUtf8Result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsParsedDateMonthDayFromUtf8Result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::ParsedDate { &raw const self.bytes as *mut *mut opaque::ParsedDate }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsParsedDateMonthDayFromUtf16Result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsParsedDateMonthDayFromUtf16Result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut *mut opaque::ParsedDate { &raw const self.bytes as *mut *mut opaque::ParsedDate }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

impl ParsedDate {
    #[inline]
    pub unsafe fn from_utf8(
        ret: *mut result<UniquePtrParsedDate, TemporalError>,
        s: basic_string_view<i8, CharTraitsI8>,
    ) {
        let mut result = temporal_rs_parsed_date_from_utf8(DiplomatStringView { data: s.data(), len: s.size() });
        *ret = {
            if result.is_ok {
                <result<UniquePtrParsedDate, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrParsedDate>::new(
                        &mut rt::scoped(UniquePtrParsedDate::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrParsedDate, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn from_utf16(
        ret: *mut result<UniquePtrParsedDate, TemporalError>,
        s: basic_string_view<u16, CharTraitsU16>,
    ) {
        let mut result = temporal_rs_parsed_date_from_utf16(DiplomatString16View { data: s.data(), len: s.size() });
        *ret = {
            if result.is_ok {
                <result<UniquePtrParsedDate, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrParsedDate>::new(
                        &mut rt::scoped(UniquePtrParsedDate::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrParsedDate, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn year_month_from_utf8(
        ret: *mut result<UniquePtrParsedDate, TemporalError>,
        s: basic_string_view<i8, CharTraitsI8>,
    ) {
        let mut result =
            temporal_rs_parsed_date_year_month_from_utf8(DiplomatStringView { data: s.data(), len: s.size() });
        *ret = {
            if result.is_ok {
                <result<UniquePtrParsedDate, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrParsedDate>::new(
                        &mut rt::scoped(UniquePtrParsedDate::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrParsedDate, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn year_month_from_utf16(
        ret: *mut result<UniquePtrParsedDate, TemporalError>,
        s: basic_string_view<u16, CharTraitsU16>,
    ) {
        let mut result =
            temporal_rs_parsed_date_year_month_from_utf16(DiplomatString16View { data: s.data(), len: s.size() });
        *ret = {
            if result.is_ok {
                <result<UniquePtrParsedDate, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrParsedDate>::new(
                        &mut rt::scoped(UniquePtrParsedDate::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrParsedDate, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn month_day_from_utf8(
        ret: *mut result<UniquePtrParsedDate, TemporalError>,
        s: basic_string_view<i8, CharTraitsI8>,
    ) {
        let mut result =
            temporal_rs_parsed_date_month_day_from_utf8(DiplomatStringView { data: s.data(), len: s.size() });
        *ret = {
            if result.is_ok {
                <result<UniquePtrParsedDate, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrParsedDate>::new(
                        &mut rt::scoped(UniquePtrParsedDate::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrParsedDate, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn month_day_from_utf16(
        ret: *mut result<UniquePtrParsedDate, TemporalError>,
        s: basic_string_view<u16, CharTraitsU16>,
    ) {
        let mut result =
            temporal_rs_parsed_date_month_day_from_utf16(DiplomatString16View { data: s.data(), len: s.size() });
        *ret = {
            if result.is_ok {
                <result<UniquePtrParsedDate, TemporalError>>::new(
                    &mut rt::scoped(Ok::<UniquePtrParsedDate>::new(
                        &mut rt::scoped(UniquePtrParsedDate::with_p(Self::from_ffi(*result.ok()))).0,
                    ))
                    .0,
                )
            } else {
                <result<UniquePtrParsedDate, TemporalError>>::from_err(&mut Err::<TemporalError>::new(
                    &mut TemporalError::from_ffi(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn as_ffi(this: *const Self) -> *const opaque::ParsedDate { this as *const opaque::ParsedDate }

    #[inline]
    pub unsafe fn from_ffi(ptr: *mut opaque::ParsedDate) -> *mut Self { ptr as *mut Self }

    #[inline]
    pub unsafe fn operator_delete(ptr: *mut rt::c_void) {
        temporal_rs_parsed_date_destroy(ptr as *mut opaque::ParsedDate);
    }
}

impl OperatorDelete for ParsedDate {
    #[inline(always)]
    unsafe fn operator_delete(ptr: *mut rt::c_void) { ParsedDate::operator_delete(ptr) }
}
