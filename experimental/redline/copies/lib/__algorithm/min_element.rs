//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/min_element.h

use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_TargetFlagEntry_ptr, op_eq___wrap_iter_TargetFlagEntry_ptr_ref,
};
use crate::experimental::redline::copies::lib::__type_traits::invoke::{
    __invoke_Lambda_ref_93a1, __invoke___identity_ref_98b1,
};
use crate::experimental::redline::engine::fuzzer::Fuzzer_RecordTargetFlags_Lambda;
use crate::lib::__functional::identity::__identity;

#[inline]
pub unsafe fn __min_element_Lambda_ref_304c(
    mut __first: __wrap_iter_TargetFlagEntry_ptr,
    __last: __wrap_iter_TargetFlagEntry_ptr,
    __comp: *mut Fuzzer_RecordTargetFlags_Lambda,
    __proj: __identity,
) -> __wrap_iter_TargetFlagEntry_ptr {
    if op_eq___wrap_iter_TargetFlagEntry_ptr_ref(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !{
        let p_1 = __wrap_iter_TargetFlagEntry_ptr::op_inc(&raw mut i) as *const __wrap_iter_TargetFlagEntry_ptr;
        op_eq___wrap_iter_TargetFlagEntry_ptr_ref(*p_1, __last)
    } {
        if __invoke_Lambda_ref_93a1(
            __comp,
            __invoke___identity_ref_98b1(__proj, i.op_deref()),
            __invoke___identity_ref_98b1(__proj, __first.op_deref()),
        ) {
            __first = i;
        }
    }
    __first
}

#[inline]
pub unsafe fn __min_element_Lambda_ref_cf85(
    __first: __wrap_iter_TargetFlagEntry_ptr,
    __last: __wrap_iter_TargetFlagEntry_ptr,
    __comp: *mut Fuzzer_RecordTargetFlags_Lambda,
) -> __wrap_iter_TargetFlagEntry_ptr {
    let proj: __identity = rt::zeroed!(__identity);
    __min_element_Lambda_ref_304c(__first, __last, __comp, proj)
}

#[inline]
pub unsafe fn min_element_b461(
    __first: __wrap_iter_TargetFlagEntry_ptr,
    __last: __wrap_iter_TargetFlagEntry_ptr,
    mut __comp: Fuzzer_RecordTargetFlags_Lambda,
) -> __wrap_iter_TargetFlagEntry_ptr {
    __min_element_Lambda_ref_cf85(__first, __last, &raw mut __comp)
}
