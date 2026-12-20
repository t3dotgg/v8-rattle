//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/lower_bound.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__functional::identity::__identity;
use crate::src::copies::lib::__algorithm::half_positive::__half_positive_isize_0;
use crate::test_::common::copies::lib::__iterator::wrap_iter::__wrap_iter_TestInfo_ptr_ptr;
use crate::test_::common::copies::lib::__type_traits::invoke::{
    __Cr___invoke___identity_ref_TestInfo_ptr_ref___identity_ref_TestInfo_ptr_ref_88_5cef0, __invoke_Lambda_ref_b00c,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;
use crate::third_party::googletest::src::googletest::src::gtest::TestSuite_Run_Lambda;

#[inline]
pub unsafe fn __lower_bound_bisecting_4fad(
    mut __first: __wrap_iter_TestInfo_ptr_ptr,
    __value: *const *mut TestInfo,
    mut __len: isize,
    __comp: *mut TestSuite_Run_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_TestInfo_ptr_ptr {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_b697(&raw mut m, l2);
        if __invoke_Lambda_ref_b00c(
            __comp,
            *__Cr___invoke___identity_ref_TestInfo_ptr_ref___identity_ref_TestInfo_ptr_ref_88_5cef0(
                *__proj,
                m.op_deref(),
            ),
            *__value,
        ) {
            __first = *__wrap_iter_TestInfo_ptr_ptr::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_b8ce(
    __first: __wrap_iter_TestInfo_ptr_ptr,
    __last: __wrap_iter_TestInfo_ptr_ptr,
    __value: *const *mut TestInfo,
    __comp: *mut TestSuite_Run_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_TestInfo_ptr_ptr {
    let dist = _IterOps__ClassicAlgPolicy::distance___wrap_iter_TestInfo_ptr_ptr(__first, __last);
    __lower_bound_bisecting_4fad(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn lower_bound_d360(
    __first: __wrap_iter_TestInfo_ptr_ptr,
    __last: __wrap_iter_TestInfo_ptr_ptr,
    __value: *const *mut TestInfo,
    mut __comp: TestSuite_Run_Lambda,
) -> __wrap_iter_TestInfo_ptr_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_b8ce(__first, __last, __value, &raw mut __comp, &raw mut proj)
}
