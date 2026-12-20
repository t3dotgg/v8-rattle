//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/lexicographical_compare.h

use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__algorithm::unwrap_iter::__Cr___unwrap_iter_T_62_94129;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::test_::unittests::copies::lib::__algorithm::mismatch::mismatch_i8_ptr_i8_ptr;

/// If the comparison operation is equivalent to < and that is a total order, we know that we can use equality comparison
/// on that type instead to extract some information. Furthermore, if equality comparison on that type is trivial, the
/// user can't observe that we're calling it. So instead of using the user-provided total order, we use std::mismatch,
/// which uses equality comparison (and is vertorized). Additionally, if the type is trivially lexicographically
/// comparable, we can go one step further and use std::memcmp directly instead of calling std::mismatch.
#[inline]
pub unsafe fn __lexicographical_compare_i8___identity_5f40(
    __first1: *mut i8,
    __last1: *mut i8,
    __first2: *mut i8,
    __last2: *mut i8,
    p5: __Cr___less_9257e,
    p6: __identity,
    p7: __identity,
) -> bool {
    // _LIBCPP_HAS_WIDE_CHARACTERS
    let res = mismatch_i8_ptr_i8_ptr(__first1, __last1, __first2, __last2);
    if res.second == __last2 {
        return false;
    }
    if res.first == __last1 {
        return true;
    }
    *res.first < *res.second
}

#[inline]
pub unsafe fn lexicographical_compare_018c(
    __first1: __wrap_iter<*mut i8>,
    __last1: __wrap_iter<*mut i8>,
    __first2: __wrap_iter<*mut i8>,
    __last2: __wrap_iter<*mut i8>,
    __comp: __Cr___less_9257e,
) -> bool {
    let proj = rt::room!(__identity);
    __lexicographical_compare_i8___identity_5f40(
        __Cr___unwrap_iter_T_62_94129::<*mut i8>(__first1),
        __Cr___unwrap_iter_T_62_94129::<*mut i8>(__last1),
        __Cr___unwrap_iter_T_62_94129::<*mut i8>(__first2),
        __Cr___unwrap_iter_T_62_94129::<*mut i8>(__last2),
        __comp,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn lexicographical_compare_5cce(
    __first1: __wrap_iter<*mut i8>,
    __last1: __wrap_iter<*mut i8>,
    __first2: __wrap_iter<*mut i8>,
    __last2: __wrap_iter<*mut i8>,
) -> bool {
    lexicographical_compare_018c(__first1, __last1, __first2, __last2, rt::zeroed!(__Cr___less_9257e))
}
