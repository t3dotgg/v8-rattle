//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/make_optional.h

use crate::lib::__optional::optional::optional_string;
use crate::lib::string::string;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OwnedRelativeTo::temporal_rs_OwnedRelativeTo;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::temporal_rs_TemporalError;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::temporal_rs_TimeZone;
use crate::src::copies::lib::__memory::unique_ptr::{
    unique_ptr_Duration, unique_ptr_Instant, unique_ptr_ParsedDate, unique_ptr_ParsedDateTime,
    unique_ptr_ParsedZonedDateTime, unique_ptr_PlainDate, unique_ptr_PlainDateTime, unique_ptr_PlainMonthDay,
    unique_ptr_PlainTime, unique_ptr_PlainYearMonth, unique_ptr_Provider, unique_ptr_ZonedDateTime,
};
use crate::src::copies::lib::__optional::optional::{
    optional_OwnedRelativeTo, optional_TemporalError, optional_TimeZone, optional_Unit, optional_bool, optional_f64,
    optional_i8, optional_isize, optional_optional_Unit, optional_u32, optional_unique_ptr_Duration,
    optional_unique_ptr_Instant, optional_unique_ptr_ParsedDate, optional_unique_ptr_ParsedDateTime,
    optional_unique_ptr_ParsedZonedDateTime, optional_unique_ptr_PlainDate, optional_unique_ptr_PlainDateTime,
    optional_unique_ptr_PlainMonthDay, optional_unique_ptr_PlainTime, optional_unique_ptr_PlainYearMonth,
    optional_unique_ptr_Provider, optional_unique_ptr_ZonedDateTime,
};

#[inline]
pub unsafe fn make_optional_bool_0(__v: bool) -> optional_bool { optional_bool::new_bool_0(__v) }

#[inline]
pub unsafe fn make_optional_f64_0(__v: f64) -> optional_f64 { optional_f64::new_f64_0(__v) }

#[inline]
pub unsafe fn make_optional_isize_0(__v: isize) -> optional_isize { optional_isize::new_isize_0(__v) }

#[inline]
pub unsafe fn make_optional_i8_0(__v: i8) -> optional_i8 { optional_i8::new_i8_0(__v) }

#[inline]
pub unsafe fn make_optional_optional_Unit_0(__v: optional_Unit) -> optional_optional_Unit {
    optional_optional_Unit::new_optional_Unit_0(__v)
}

#[inline]
pub unsafe fn make_optional_string_0(ret: *mut optional_string, __v: *mut string) {
    optional_string::__Cr_ctor_string_0_string_ref_389_4b8f5(ret, __v);
}

#[inline]
pub unsafe fn make_optional_unique_ptr_Duration_0(
    ret: *mut optional_unique_ptr_Duration,
    __v: *mut unique_ptr_Duration,
) {
    *ret = optional_unique_ptr_Duration::new_unique_ptr_Duration_0(__v);
}

#[inline]
pub unsafe fn make_optional_unique_ptr_Instant_0(ret: *mut optional_unique_ptr_Instant, __v: *mut unique_ptr_Instant) {
    *ret = optional_unique_ptr_Instant::new_unique_ptr_Instant_0(__v);
}

#[inline]
pub unsafe fn make_optional_unique_ptr_ParsedDate_0(
    ret: *mut optional_unique_ptr_ParsedDate,
    __v: *mut unique_ptr_ParsedDate,
) {
    *ret = optional_unique_ptr_ParsedDate::new_unique_ptr_ParsedDate_0(__v);
}

#[inline]
pub unsafe fn make_optional_unique_ptr_ParsedDateTime_0(
    ret: *mut optional_unique_ptr_ParsedDateTime,
    __v: *mut unique_ptr_ParsedDateTime,
) {
    *ret = optional_unique_ptr_ParsedDateTime::new_unique_ptr_ParsedDateTime_0(__v);
}

#[inline]
pub unsafe fn make_optional_unique_ptr_ParsedZonedDateTime_0(
    ret: *mut optional_unique_ptr_ParsedZonedDateTime,
    __v: *mut unique_ptr_ParsedZonedDateTime,
) {
    *ret = optional_unique_ptr_ParsedZonedDateTime::new_unique_ptr_ParsedZonedDateTime_0(__v);
}

#[inline]
pub unsafe fn make_optional_unique_ptr_PlainDate_0(
    ret: *mut optional_unique_ptr_PlainDate,
    __v: *mut unique_ptr_PlainDate,
) {
    *ret = optional_unique_ptr_PlainDate::new_unique_ptr_PlainDate_0(__v);
}

#[inline]
pub unsafe fn make_optional_unique_ptr_PlainDateTime_0(
    ret: *mut optional_unique_ptr_PlainDateTime,
    __v: *mut unique_ptr_PlainDateTime,
) {
    *ret = optional_unique_ptr_PlainDateTime::new_unique_ptr_PlainDateTime_0(__v);
}

#[inline]
pub unsafe fn make_optional_unique_ptr_PlainMonthDay_0(
    ret: *mut optional_unique_ptr_PlainMonthDay,
    __v: *mut unique_ptr_PlainMonthDay,
) {
    *ret = optional_unique_ptr_PlainMonthDay::new_unique_ptr_PlainMonthDay_0(__v);
}

#[inline]
pub unsafe fn make_optional_unique_ptr_PlainTime_0(
    ret: *mut optional_unique_ptr_PlainTime,
    __v: *mut unique_ptr_PlainTime,
) {
    *ret = optional_unique_ptr_PlainTime::new_unique_ptr_PlainTime_0(__v);
}

#[inline]
pub unsafe fn make_optional_unique_ptr_PlainYearMonth_0(
    ret: *mut optional_unique_ptr_PlainYearMonth,
    __v: *mut unique_ptr_PlainYearMonth,
) {
    *ret = optional_unique_ptr_PlainYearMonth::new_unique_ptr_PlainYearMonth_0(__v);
}

#[inline]
pub unsafe fn make_optional_unique_ptr_Provider_0(
    ret: *mut optional_unique_ptr_Provider,
    __v: *mut unique_ptr_Provider,
) {
    *ret = optional_unique_ptr_Provider::new_unique_ptr_Provider_0(__v);
}

#[inline]
pub unsafe fn make_optional_unique_ptr_ZonedDateTime_0(
    ret: *mut optional_unique_ptr_ZonedDateTime,
    __v: *mut unique_ptr_ZonedDateTime,
) {
    *ret = optional_unique_ptr_ZonedDateTime::new_unique_ptr_ZonedDateTime_0(__v);
}

#[inline]
pub unsafe fn make_optional_OwnedRelativeTo_0(
    ret: *mut optional_OwnedRelativeTo,
    __v: *mut temporal_rs_OwnedRelativeTo,
) {
    *ret = optional_OwnedRelativeTo::new_OwnedRelativeTo_0(__v);
}

#[inline]
pub unsafe fn make_optional_TemporalError_0(__v: *mut temporal_rs_TemporalError) -> optional_TemporalError {
    optional_TemporalError::new_TemporalError_0(__v)
}

#[inline]
pub unsafe fn make_optional_TimeZone_0(__v: *mut temporal_rs_TimeZone) -> optional_TimeZone {
    optional_TimeZone::new_TimeZone_0(__v)
}

#[inline]
pub unsafe fn make_optional_u32_0(__v: u32) -> optional_u32 { optional_u32::new_u32_0(__v) }
