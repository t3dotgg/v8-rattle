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

use crate::lib::algorithm::copy;
use crate::lib::iterator::{__wrap_iter, begin_2, begin_3, end_2, end_3};
use crate::lib::string::string;
use crate::lib::string_view::string_view;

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
pub unsafe fn c_begin_string(c: *const string) -> __wrap_iter<*const i8> { begin_3(c) }

#[inline]
pub unsafe fn c_begin_string_view(c: string_view) -> __wrap_iter<*const i8> { begin_2(c) }

rt::forward!(*const string as CBegin<string>: c_begin(c: Self) -> __wrap_iter<*const i8> = c_begin_string);
rt::forward!(string_view as CBegin<string_view>: c_begin(c: Self) -> __wrap_iter<*const i8> = c_begin_string_view);

#[inline]
pub unsafe fn c_end_string(c: *const string) -> __wrap_iter<*const i8> { end_3(c) }

#[inline]
pub unsafe fn c_end_string_view(c: string_view) -> __wrap_iter<*const i8> { end_2(c) }

rt::forward!(*const string as CEnd<string>: c_end(c: Self) -> __wrap_iter<*const i8> = c_end_string);
rt::forward!(string_view as CEnd<string_view>: c_end(c: Self) -> __wrap_iter<*const i8> = c_end_string_view);

pub trait CBegin<C>: Sized {
    unsafe fn c_begin(c: Self) -> __wrap_iter<*const i8>;
}

pub trait CEnd<C>: Sized {
    unsafe fn c_end(c: Self) -> __wrap_iter<*const i8>;
}

// ------------------------------------------------------------------------------
// <algorithm> Modifying sequence operations
// ------------------------------------------------------------------------------

/// c_copy()
///
/// Container-based version of the <algorithm> `std::copy()` function to copy a
/// container's elements into an iterator.
#[inline]
pub unsafe fn c_copy<InputSequence: Copy, T: Copy>(input: T, output: *mut i8) -> *mut i8
where
    T: CBegin<InputSequence> + CEnd<InputSequence>,
{
    copy::<_, *mut i8, *const i8>(
        <T as CBegin<InputSequence>>::c_begin(input),
        <T as CEnd<InputSequence>>::c_end(input),
        output,
    )
}
