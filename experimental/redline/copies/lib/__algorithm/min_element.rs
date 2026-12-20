//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/min_element.h

use crate::experimental::redline::copies::lib::__type_traits::invoke::__invoke_Lambda_ref_93a1;
use crate::experimental::redline::engine::fuzzer::{Fuzzer_RecordTargetFlags_Lambda, Fuzzer_TargetFlagEntry};
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__type_traits::invoke::__invoke___identity_ref;

#[inline]
pub unsafe fn __min_element_Lambda_ref_304c(
    mut __first: __wrap_iter<*mut Fuzzer_TargetFlagEntry>,
    __last: __wrap_iter<*mut Fuzzer_TargetFlagEntry>,
    __comp: *mut Fuzzer_RecordTargetFlags_Lambda,
    __proj: __identity,
) -> __wrap_iter<*mut Fuzzer_TargetFlagEntry> {
    if __Cr_op_eq_T_T_bc68b::<Fuzzer_TargetFlagEntry>(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !{
        let p_1 = __wrap_iter::<*mut Fuzzer_TargetFlagEntry>::__Cr_op_inc_0be8d(&raw mut i)
            as *const __wrap_iter<*mut Fuzzer_TargetFlagEntry>;
        __Cr_op_eq_T_T_bc68b::<Fuzzer_TargetFlagEntry>(*p_1, __last)
    } {
        if __invoke_Lambda_ref_93a1(
            __comp,
            __invoke___identity_ref::<*mut Fuzzer_TargetFlagEntry>(__proj, i.op_deref()),
            __invoke___identity_ref::<*mut Fuzzer_TargetFlagEntry>(__proj, __first.op_deref()),
        ) {
            __first = i;
        }
    }
    __first
}

#[inline]
pub unsafe fn __min_element_Lambda_ref_cf85(
    __first: __wrap_iter<*mut Fuzzer_TargetFlagEntry>,
    __last: __wrap_iter<*mut Fuzzer_TargetFlagEntry>,
    __comp: *mut Fuzzer_RecordTargetFlags_Lambda,
) -> __wrap_iter<*mut Fuzzer_TargetFlagEntry> {
    let proj: __identity = rt::zeroed!(__identity);
    __min_element_Lambda_ref_304c(__first, __last, __comp, proj)
}

#[inline]
pub unsafe fn min_element_b461(
    __first: __wrap_iter<*mut Fuzzer_TargetFlagEntry>,
    __last: __wrap_iter<*mut Fuzzer_TargetFlagEntry>,
    mut __comp: Fuzzer_RecordTargetFlags_Lambda,
) -> __wrap_iter<*mut Fuzzer_TargetFlagEntry> {
    __min_element_Lambda_ref_cf85(__first, __last, &raw mut __comp)
}
