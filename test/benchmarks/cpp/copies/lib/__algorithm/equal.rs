// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/equal.h

use crate::lib::__algorithm::unwrap_iter::__Cr___unwrap_iter_T_62_94129;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__type_traits::invoke::__invoke___identity_ref;
use crate::test_::benchmarks::cpp::copies::lib::__type_traits::invoke::__invoke_Lambda_ref_i8_ref_i8_ref;
use crate::third_party::google_benchmark_chrome::src::src::sysinfo::GetCPUCyclesPerSecond_Lambda_call_Lambda;

#[inline]
pub unsafe fn __equal_iter_impl_const_i8_ptr_5ca4(
    mut __first1: *const i8,
    __last1: *const i8,
    mut __first2: *const i8,
    __pred: *mut GetCPUCyclesPerSecond_Lambda_call_Lambda,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while __first1 != __last1 {
        if !__invoke_Lambda_ref_i8_ref_i8_ref(
            __pred,
            *__invoke___identity_ref::<*const i8>(__proj1, __first1),
            *__invoke___identity_ref::<*const i8>(__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn equal_14bf(
    __first1: __wrap_iter<*const i8>,
    __last1: __wrap_iter<*const i8>,
    __first2: __wrap_iter<*const i8>,
    mut __pred: GetCPUCyclesPerSecond_Lambda_call_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_const_i8_ptr_5ca4(
        __Cr___unwrap_iter_T_62_94129::<*const i8>(__first1),
        __Cr___unwrap_iter_T_62_94129::<*const i8>(__last1),
        __Cr___unwrap_iter_T_62_94129::<*const i8>(__first2),
        &raw mut __pred,
        proj,
        proj,
    )
}
