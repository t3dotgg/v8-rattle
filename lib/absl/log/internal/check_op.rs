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

use crate::imports::{construct_with_exprtext, for_var2, new_string};
use crate::lib::ostream::{Shl, basic_ostream};
use crate::lib::sstream::basic_ostringstream;
use crate::third_party::abseil_cpp::absl::status::status::Status;

/// Convert a Status or a StatusOr to its underlying status value.
///
/// (This implementation does not require a dep on absl::Status to work.)
#[inline]
pub unsafe fn as_status(s: *const Status) -> *const Status { s }

/// A helper class for formatting `expr (V1 vs. V2)` in a `CHECK_XX` statement.
/// See `make_check_op_string` for sample usage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckOpMessageBuilder {
    pub stream: basic_ostringstream,
}

impl CheckOpMessageBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { basic_ostringstream::destroy(&raw mut (*this).stream); }

    /// For inserting the first variable.
    #[inline]
    pub unsafe fn for_var1(this: *mut Self) -> *mut basic_ostream { &raw mut (*this).stream as *mut basic_ostream }
}

impl rt::Destroy for CheckOpMessageBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut CheckOpMessageBuilder) { CheckOpMessageBuilder::destroy(this) }
}

/// This formats a value for a failing `CHECK_XX` statement.  Ordinarily, it uses
/// the definition for `operator<<`, with a few special cases below.
#[inline]
pub unsafe fn make_check_op_value_string<T: Copy>(os: *mut basic_ostream, v: T)
where
    basic_ostream: Shl<T>,
{
    <basic_ostream as Shl<T>>::shl(os, v);
}

/// Build the error message string.  Specify no inlining for code size.
#[inline(never)]
pub unsafe fn make_check_op_string<T1: Copy, T2: Copy>(v1: T1, v2: T2, exprtext: *const i8) -> *const i8
where
    basic_ostream: Shl<T1> + Shl<T2>,
{
    rt::object!(CheckOpMessageBuilder, comb = construct_with_exprtext(exprtext));
    make_check_op_value_string::<T1>(CheckOpMessageBuilder::for_var1(comb), v1);
    make_check_op_value_string::<T2>(for_var2(comb), v2);
    new_string(comb)
}

#[inline(always)]
pub unsafe fn check_eq_impl(v1: i32, v2: i32, exprtext: *const i8) -> *const i8 {
    check_eq_impl_v1_i32(&raw const v1, &raw const v2, exprtext)
}

#[inline(always)]
pub unsafe fn check_eq_impl_v1_i32(v1: *const i32, v2: *const i32, exprtext: *const i8) -> *const i8 {
    if *v1 == *v2 {
        std::ptr::null::<i8>()
    } else {
        make_check_op_string::<isize, isize>(*v1 as isize, *v2 as isize, exprtext)
    }
}

#[inline(always)]
pub unsafe fn check_eq_impl_v1_usize(v1: *const usize, v2: *const i32, exprtext: *const i8) -> *const i8 {
    if *v1 == *v2 as usize {
        std::ptr::null::<i8>()
    } else {
        make_check_op_string::<usize, isize>(*v1, *v2 as isize, exprtext)
    }
}

#[inline(always)]
pub unsafe fn check_eq_impl_usize(v1: *const usize, v2: *const usize, exprtext: *const i8) -> *const i8 {
    if *v1 == *v2 { std::ptr::null::<i8>() } else { make_check_op_string::<usize, usize>(*v1, *v2, exprtext) }
}

#[inline(always)]
pub unsafe fn check_ge_impl(v1: *const usize, v2: *const usize, exprtext: *const i8) -> *const i8 {
    if *v1 >= *v2 { std::ptr::null::<i8>() } else { make_check_op_string::<usize, usize>(*v1, *v2, exprtext) }
}

#[inline(always)]
pub unsafe fn check_gt_impl(v1: i32, v2: i32, exprtext: *const i8) -> *const i8 {
    check_gt_impl_i32(&raw const v1, &raw const v2, exprtext)
}

#[inline(always)]
pub unsafe fn check_gt_impl_i32(v1: *const i32, v2: *const i32, exprtext: *const i8) -> *const i8 {
    if *v1 > *v2 {
        std::ptr::null::<i8>()
    } else {
        make_check_op_string::<isize, isize>(*v1 as isize, *v2 as isize, exprtext)
    }
}
