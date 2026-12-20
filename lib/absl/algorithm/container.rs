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

use crate::lib::algorithm::copy_3;
use crate::lib::iterator::__wrap_iter;
use crate::src::base::small_vector::{Begin, End};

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
pub unsafe fn c_begin<T: Copy, C: Copy>(c: T) -> __wrap_iter<*const i8>
where
    T: Begin<__wrap_iter<*const i8>, C>,
{
    <T as Begin<__wrap_iter<*const i8>, C>>::begin(c)
}

#[inline]
pub unsafe fn c_end<T: Copy, C: Copy>(c: T) -> __wrap_iter<*const i8>
where
    T: End<__wrap_iter<*const i8>, C>,
{
    <T as End<__wrap_iter<*const i8>, C>>::end(c)
}

// ------------------------------------------------------------------------------
// <algorithm> Modifying sequence operations
// ------------------------------------------------------------------------------

/// c_copy()
///
/// Container-based version of the <algorithm> `std::copy()` function to copy a
/// container's elements into an iterator.
#[inline]
pub unsafe fn c_copy<T: Copy, InputSequence: Copy>(input: T, output: *mut i8) -> *mut i8
where
    T: Begin<__wrap_iter<*const i8>, InputSequence> + End<__wrap_iter<*const i8>, InputSequence>,
{
    copy_3::<__wrap_iter<*const i8>, i8>(c_begin::<T, InputSequence>(input), c_end::<T, InputSequence>(input), output)
}
