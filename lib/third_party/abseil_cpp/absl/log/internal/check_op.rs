// Copyright 2022 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// -----------------------------------------------------------------------------
// File: log/internal/check_op.h
// -----------------------------------------------------------------------------
//
// This file declares helpers routines and macros used to implement `CHECK`
// macros.
//
// From third_party/abseil-cpp/absl/log/internal/check_op.h

use crate::imports::{ForVar2, NewString, log_internal_ctor_i8_ptr};
use crate::lib::__ostream::basic_ostream::ostream;
use crate::lib::sstream::ostringstream;
use crate::lib::third_party::abseil_cpp::absl::log::internal::nullguard::{NullGuard_isize, NullGuard_usize};
use crate::third_party::abseil_cpp::absl::status::status::Status;

// Convert a Status or a StatusOr to its underlying status value.
//
// (This implementation does not require a dep on absl::Status to work.)
#[inline]
pub unsafe fn AsStatus(s: *const Status) -> *const Status { s }

// A helper class for formatting `expr (V1 vs. V2)` in a `CHECK_XX` statement.
// See `MakeCheckOpString` for sample usage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckOpMessageBuilder {
    pub stream_: ostringstream,
}

impl rt::Destroy for CheckOpMessageBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut CheckOpMessageBuilder) { CheckOpMessageBuilder::dtor(this) }
}

impl CheckOpMessageBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ostringstream::dtor(&raw mut (*this).stream_); }

    // For inserting the first variable.
    #[inline]
    pub unsafe fn ForVar1(this: *mut Self) -> *mut ostream { &raw mut (*this).stream_ as *mut ostream }
}

// This formats a value for a failing `CHECK_XX` statement.  Ordinarily, it uses
// the definition for `operator<<`, with a few special cases below.
#[inline]
pub unsafe fn MakeCheckOpValueString_isize(os: *mut ostream, v: *const isize) {
    ostream::op_shl_isize(os, *NullGuard_isize::Guard(v));
}

#[inline]
pub unsafe fn MakeCheckOpValueString_usize(os: *mut ostream, v: *const usize) {
    ostream::op_shl_usize(os, *NullGuard_usize::Guard(v));
}

#[inline(never)]
pub unsafe fn MakeCheckOpString_isize_isize(v1: isize, v2: isize, exprtext: *const i8) -> *const i8 {
    rt::large!(comb, CheckOpMessageBuilder);
    log_internal_ctor_i8_ptr(comb, exprtext);
    let _comb = rt::guard(comb);
    MakeCheckOpValueString_isize(CheckOpMessageBuilder::ForVar1(comb), &raw const v1);
    MakeCheckOpValueString_isize(ForVar2(comb), &raw const v2);
    NewString(comb)
}

#[inline(never)]
pub unsafe fn MakeCheckOpString_usize_isize(v1: usize, v2: isize, exprtext: *const i8) -> *const i8 {
    rt::large!(comb, CheckOpMessageBuilder);
    log_internal_ctor_i8_ptr(comb, exprtext);
    let _comb = rt::guard(comb);
    MakeCheckOpValueString_usize(CheckOpMessageBuilder::ForVar1(comb), &raw const v1);
    MakeCheckOpValueString_isize(ForVar2(comb), &raw const v2);
    NewString(comb)
}

#[inline(never)]
pub unsafe fn MakeCheckOpString_usize_usize(v1: usize, v2: usize, exprtext: *const i8) -> *const i8 {
    rt::large!(comb, CheckOpMessageBuilder);
    log_internal_ctor_i8_ptr(comb, exprtext);
    let _comb = rt::guard(comb);
    MakeCheckOpValueString_usize(CheckOpMessageBuilder::ForVar1(comb), &raw const v1);
    MakeCheckOpValueString_usize(ForVar2(comb), &raw const v2);
    NewString(comb)
}

#[inline(always)]
pub unsafe fn Check_EQImpl(v1: i32, v2: i32, exprtext: *const i8) -> *const i8 {
    Check_EQImpl_i32_i32(&raw const v1, &raw const v2, exprtext)
}

#[inline(always)]
pub unsafe fn Check_EQImpl_i32_i32(v1: *const i32, v2: *const i32, exprtext: *const i8) -> *const i8 {
    if *v1 == *v2 {
        std::ptr::null::<i8>()
    } else {
        MakeCheckOpString_isize_isize(*v1 as isize, *v2 as isize, exprtext)
    }
}

#[inline(always)]
pub unsafe fn Check_EQImpl_usize_i32(v1: *const usize, v2: *const i32, exprtext: *const i8) -> *const i8 {
    if *v1 == *v2 as usize {
        std::ptr::null::<i8>()
    } else {
        MakeCheckOpString_usize_isize(*v1, *v2 as isize, exprtext)
    }
}

#[inline(always)]
pub unsafe fn Check_EQImpl_usize_usize(v1: *const usize, v2: *const usize, exprtext: *const i8) -> *const i8 {
    if *v1 == *v2 { std::ptr::null::<i8>() } else { MakeCheckOpString_usize_usize(*v1, *v2, exprtext) }
}

#[inline(always)]
pub unsafe fn Check_GEImpl_usize_usize(v1: *const usize, v2: *const usize, exprtext: *const i8) -> *const i8 {
    if *v1 >= *v2 { std::ptr::null::<i8>() } else { MakeCheckOpString_usize_usize(*v1, *v2, exprtext) }
}

#[inline(always)]
pub unsafe fn Check_GTImpl(v1: i32, v2: i32, exprtext: *const i8) -> *const i8 {
    Check_GTImpl_i32_i32(&raw const v1, &raw const v2, exprtext)
}

#[inline(always)]
pub unsafe fn Check_GTImpl_i32_i32(v1: *const i32, v2: *const i32, exprtext: *const i8) -> *const i8 {
    if *v1 > *v2 { std::ptr::null::<i8>() } else { MakeCheckOpString_isize_isize(*v1 as isize, *v2 as isize, exprtext) }
}

#[inline]
pub unsafe fn GetReferenceableValue(t: i32) -> i32 { t }

#[inline]
pub unsafe fn GetReferenceableValue_usize(t: usize) -> usize { t }
