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
use crate::src::torque::copies::lib::__algorithm::half_positive::__half_positive_isize_0;
use crate::src::torque::copies::lib::__iterator::wrap_iter::__wrap_iter_ExternMacro_ptr_ptr;
use crate::src::torque::copies::lib::__type_traits::invoke::{__invoke_Lambda_ref_9158, __invoke___identity_ref_8643};
use crate::src::torque::declarable::ExternMacro;
use crate::src::torque::rust_generator::NameOverloads_Lambda_1474;

#[inline]
pub unsafe fn __upper_bound_5a51(
    mut __first: __wrap_iter_ExternMacro_ptr_ptr,
    __last: __wrap_iter_ExternMacro_ptr_ptr,
    __value: *const *const ExternMacro,
    __comp: *mut NameOverloads_Lambda_1474,
    __proj: *mut __identity,
) -> __wrap_iter_ExternMacro_ptr_ptr {
    let mut len = _IterOps__ClassicAlgPolicy::distance___wrap_iter_ExternMacro_ptr_ptr(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next_5119(__first, half_len);
        if __invoke_Lambda_ref_9158(__comp, *__value, *__invoke___identity_ref_8643(*__proj, mid.op_deref())) {
            len = half_len;
        } else {
            __first = *__wrap_iter_ExternMacro_ptr_ptr::op_inc(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}
