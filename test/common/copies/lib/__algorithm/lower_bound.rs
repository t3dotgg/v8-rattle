//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/lower_bound.h

use crate::lib::__algorithm::half_positive::__half_positive;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__type_traits::invoke::{__invoke_Lambda_ref_TestInfo_ptr_ref_TestInfo_ptr_ref_88, __invoke___identity_ref};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;
use crate::third_party::googletest::src::googletest::src::gtest::TestSuite_Run_Lambda;

#[inline]
pub unsafe fn __lower_bound_bisecting_4fad(
    mut __first: __wrap_iter<*mut *mut TestInfo>,
    __value: *const *mut TestInfo,
    mut __len: isize,
    __comp: *mut TestSuite_Run_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*mut *mut TestInfo> {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<*mut TestInfo>(&raw mut m, l2);
        if __invoke_Lambda_ref_TestInfo_ptr_ref_TestInfo_ptr_ref_88(
            __comp,
            *__invoke___identity_ref::<*mut *mut TestInfo>(*__proj, m.op_deref()),
            *__value,
        ) {
            __first = *__wrap_iter::<*mut *mut TestInfo>::__Cr_op_inc_0be8d(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_b8ce(
    __first: __wrap_iter<*mut *mut TestInfo>,
    __last: __wrap_iter<*mut *mut TestInfo>,
    __value: *const *mut TestInfo,
    __comp: *mut TestSuite_Run_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*mut *mut TestInfo> {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<*mut TestInfo>(__first, __last);
    __lower_bound_bisecting_4fad(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn lower_bound_d360(
    __first: __wrap_iter<*mut *mut TestInfo>,
    __last: __wrap_iter<*mut *mut TestInfo>,
    __value: *const *mut TestInfo,
    mut __comp: TestSuite_Run_Lambda,
) -> __wrap_iter<*mut *mut TestInfo> {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_b8ce(__first, __last, __value, &raw mut __comp, &raw mut proj)
}
