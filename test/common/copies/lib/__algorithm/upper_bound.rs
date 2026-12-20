//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/upper_bound.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__functional::identity::__identity;
use crate::src::copies::lib::__algorithm::half_positive::__half_positive_isize_0;
use crate::test_::common::copies::lib::__iterator::wrap_iter::__wrap_iter_TestInfo_ptr_ptr;
use crate::test_::common::copies::lib::__type_traits::invoke::{
    __Cr___invoke___identity_ref_TestInfo_ptr_ref___identity_ref_TestInfo_ptr_ref_88_5cef0, __invoke_Lambda_ref_faa2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;
use crate::third_party::googletest::src::googletest::src::gtest::TestSuite_Run_Lambda;

#[inline]
pub unsafe fn __upper_bound_1c33(
    mut __first: __wrap_iter_TestInfo_ptr_ptr,
    __last: __wrap_iter_TestInfo_ptr_ptr,
    __value: *const *mut TestInfo,
    __comp: *mut TestSuite_Run_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_TestInfo_ptr_ptr {
    let mut len = _IterOps__ClassicAlgPolicy::distance___wrap_iter_TestInfo_ptr_ptr(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next___wrap_iter_TestInfo_ptr_ptr_ref(__first, half_len);
        if __invoke_Lambda_ref_faa2(
            __comp,
            *__value,
            *__Cr___invoke___identity_ref_TestInfo_ptr_ref___identity_ref_TestInfo_ptr_ref_88_5cef0(
                *__proj,
                mid.op_deref(),
            ),
        ) {
            len = half_len;
        } else {
            __first = *__wrap_iter_TestInfo_ptr_ptr::op_inc(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}
