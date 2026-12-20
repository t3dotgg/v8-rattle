//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/upper_bound.h

use crate::lib::__algorithm::half_positive::__half_positive;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__type_traits::invoke::{__invoke_Lambda_ref_TestInfo_ptr_ref_TestInfo_ptr_ref_88, __invoke___identity_ref};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;
use crate::third_party::googletest::src::googletest::src::gtest::TestSuite_Run_Lambda;

#[inline]
pub unsafe fn __upper_bound_1c33(
    mut __first: __wrap_iter<*mut *mut TestInfo>,
    __last: __wrap_iter<*mut *mut TestInfo>,
    __value: *const *mut TestInfo,
    __comp: *mut TestSuite_Run_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*mut *mut TestInfo> {
    let mut len = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<*mut TestInfo>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_f965f::<*mut TestInfo>(__first, half_len);
        if __invoke_Lambda_ref_TestInfo_ptr_ref_TestInfo_ptr_ref_88(
            __comp,
            *__value,
            *__invoke___identity_ref::<*mut *mut TestInfo>(*__proj, mid.op_deref()),
        ) {
            len = half_len;
        } else {
            __first = *__wrap_iter::<*mut *mut TestInfo>::__Cr_op_inc_0be8d(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}
