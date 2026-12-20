// Copyright 2017 The Abseil Authors.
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
// File: container.h
// -----------------------------------------------------------------------------
//
// This header file provides Container-based versions of algorithmic functions
// within the C++ standard library. The following standard library sets of
// functions are covered within this file:
//
//   * Algorithmic <iterator> functions
//   * Algorithmic <numeric> functions
//   * <algorithm> functions
//
// The standard library functions operate on iterator ranges; the functions
// within this API operate on containers, though many return iterator ranges.
//
// All functions within this API are named with a `c_` prefix. Calls such as
// `absl::c_xx(container, ...) are equivalent to std:: functions such as
// `std::xx(std::begin(cont), std::end(cont), ...)`. Functions that act on
// iterators but not conceptually on iterator ranges (e.g. `std::iter_swap`)
// have no equivalent here.
//
// For template parameter and variable naming, `C` indicates the container type
// to which the function is applied, `Pred` indicates the predicate object type
// to be used by the function and `T` indicates the applicable element type.
//
// From third_party/abseil-cpp/absl/algorithm/container.h

use crate::lib::__algorithm::copy::__Cr_copy_T_T_T_128_e7d7b;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::test_::unittests::copies::lib::__iterator::access::{
    begin_string, begin_string_view, end_string, end_string_view,
};

// container_algorithm_internal::c_begin and
// container_algorithm_internal::c_end are abbreviations for proper ADL
// lookup of std::begin and std::end, i.e.
//   using std::begin;
//   using std::end;
//   std::foo(begin(c), end(c));
// becomes
//   std::foo(container_algorithm_internal::c_begin(c),
//            container_algorithm_internal::c_end(c));
// These are meant for internal use only.

#[inline]
pub unsafe fn c_begin_const_string(c: *const basic_string<i8>) -> __wrap_iter<*const i8> { begin_string(c) }

#[inline]
pub unsafe fn c_begin_const_string_view(c: basic_string_view<i8, char_traits_i8>) -> __wrap_iter<*const i8> {
    begin_string_view(c)
}

#[inline]
pub unsafe fn c_end_const_string(c: *const basic_string<i8>) -> __wrap_iter<*const i8> { end_string(c) }

#[inline]
pub unsafe fn c_end_const_string_view(c: basic_string_view<i8, char_traits_i8>) -> __wrap_iter<*const i8> {
    end_string_view(c)
}

// ------------------------------------------------------------------------------
// <algorithm> Modifying sequence operations
// ------------------------------------------------------------------------------

/// c_copy()
///
/// Container-based version of the <algorithm> `std::copy()` function to copy a
/// container's elements into an iterator.
#[inline]
pub unsafe fn c_copy_string_i8_ptr_ref(input: *const basic_string<i8>, output: *mut i8) -> *mut i8 {
    __Cr_copy_T_T_T_128_e7d7b::<i8>(c_begin_const_string(input), c_end_const_string(input), output)
}

#[inline]
pub unsafe fn c_copy_string_view_i8_ptr_ref(input: basic_string_view<i8, char_traits_i8>, output: *mut i8) -> *mut i8 {
    __Cr_copy_T_T_T_128_e7d7b::<i8>(c_begin_const_string_view(input), c_end_const_string_view(input), output)
}
