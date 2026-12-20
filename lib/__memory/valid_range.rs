//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/valid_range.h

use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::pointer_traits::__to_address;

// A valid range as defined by the C++ Standard has the following constraints:
// - [__first, __last) is dereferenceable
// - __last is reachable from __first
// - if __first and __last are contiguous iterators, the pointers they "decay to" are correctly aligned according to the
// language rules for pointers

/// This function attempts to detect invalid ranges as defined above. Specifically, it checks bullet (2). This also means
/// that it doesn't return whether a range is actually valid, but only whether a range is definitely not valid.
/// The checks may be extended in the future.
#[inline]
pub unsafe fn __is_valid_range<_Tp: Copy>(__first: *const _Tp, __last: *const _Tp) -> bool {
    !rt::zeroed!(__Cr___less_9257e).__Cr_call_T_T_const_42_094b9::<_Tp>(__last, __first)
}

/// This function allows the compiler to assume that [__first, __last) is a valid range as defined above.
///
/// In practice, we only add explicit assumptions for bullets (1) and (3). These assumptions allow (currently only
/// clang-based compilers) to auto-vectorize algorithms that contain early returns.
#[inline]
pub unsafe fn __Cr___assume_valid_range_T_T_56_04ffb<T: Copy>(__first: *mut T, __last: *mut T) {
    std::convert::identity(*__first);
    std::convert::identity(*__last);
}

#[inline]
pub unsafe fn __Cr___assume_valid_range_T_T_56_eac0f<T: Copy>(
    __first: *mut __wrap_iter<T>,
    __last: *mut __wrap_iter<T>,
) {
    std::convert::identity(__to_address::<T>(*__first));
    std::convert::identity(__to_address::<T>(*__last));
}
