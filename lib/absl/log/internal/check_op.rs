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
use crate::lib::ostream::ostream;
use crate::lib::sstream::ostringstream;
use crate::src::base::logging::Shl;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use rt::{Place as _, Ptr, Text as _};

/// Convert a Status or a StatusOr to its underlying status value.
///
/// (This implementation does not require a dep on absl::Status to work.)
#[inline]
pub unsafe fn as_status(s: Ptr<Status>) -> Ptr<Status> { s }

/// A helper class for formatting `expr (V1 vs. V2)` in a `CHECK_XX` statement.
/// See `make_check_op_string` for sample usage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckOpMessageBuilder {
    pub stream: ostringstream,
}

impl CheckOpMessageBuilder {
    #[inline]
    pub unsafe fn destroy(&self) { self.stream.destroy(); }

    /// For inserting the first variable.
    #[inline]
    pub unsafe fn for_var1(&self) -> Ptr<ostream> { self.stream.p().cast() }
}

impl rt::Destroy for CheckOpMessageBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut CheckOpMessageBuilder) { CheckOpMessageBuilder::destroy(&*this) }
}

/// This formats a value for a failing `CHECK_XX` statement.  Ordinarily, it uses
/// the definition for `operator<<`, with a few special cases below.
#[inline]
pub unsafe fn make_check_op_value_string<T: Copy>(os: Ptr<ostream>, v: T)
where
    ostream: Shl<T>,
{
    <ostream as Shl<T>>::shl(&os, v);
}

/// Build the error message string.  Specify no inlining for code size.
#[inline(never)]
pub unsafe fn make_check_op_string<T1: Copy, T2: Copy>(v1: T1, v2: T2, exprtext: Ptr<i8>) -> Ptr<i8>
where
    ostream: Shl<T1> + Shl<T2>,
{
    rt::local!(comb, CheckOpMessageBuilder);
    construct_with_exprtext(comb.raw(), exprtext.raw());
    let _comb = rt::guard(comb);
    make_check_op_value_string(comb.for_var1(), v1);
    make_check_op_value_string(Ptr::new(for_var2(comb.raw())), v2);
    Ptr::new(new_string(comb.raw()))
}

#[inline(always)]
pub unsafe fn check_eq_impl(v1: i32, v2: i32, exprtext: Ptr<i8>) -> Ptr<i8> {
    check_eq_impl_v1_i32(v1.p(), v2.p(), exprtext)
}

#[inline(always)]
pub unsafe fn check_eq_impl_v1_i32(v1: Ptr<i32>, v2: Ptr<i32>, exprtext: Ptr<i8>) -> Ptr<i8> {
    if *v1 == *v2 { Ptr::null() } else { make_check_op_string(*v1 as isize, *v2 as isize, exprtext) }
}

#[inline(always)]
pub unsafe fn check_eq_impl_v1_usize(v1: Ptr<usize>, v2: Ptr<i32>, exprtext: Ptr<i8>) -> Ptr<i8> {
    if *v1 == *v2 as usize { Ptr::null() } else { make_check_op_string(*v1, *v2 as isize, exprtext) }
}

#[inline(always)]
pub unsafe fn check_eq_impl_usize(v1: Ptr<usize>, v2: Ptr<usize>, exprtext: Ptr<i8>) -> Ptr<i8> {
    if *v1 == *v2 { Ptr::null() } else { make_check_op_string(*v1, *v2, exprtext) }
}

#[inline(always)]
pub unsafe fn check_ge_impl(v1: Ptr<usize>, v2: Ptr<usize>, exprtext: Ptr<i8>) -> Ptr<i8> {
    if *v1 >= *v2 { Ptr::null() } else { make_check_op_string(*v1, *v2, exprtext) }
}

#[inline(always)]
pub unsafe fn check_gt_impl(v1: i32, v2: i32, exprtext: Ptr<i8>) -> Ptr<i8> {
    check_gt_impl_i32(v1.p(), v2.p(), exprtext)
}

#[inline(always)]
pub unsafe fn check_gt_impl_i32(v1: Ptr<i32>, v2: Ptr<i32>, exprtext: Ptr<i8>) -> Ptr<i8> {
    if *v1 > *v2 { Ptr::null() } else { make_check_op_string(*v1 as isize, *v2 as isize, exprtext) }
}
