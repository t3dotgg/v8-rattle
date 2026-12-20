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
use crate::lib::__type_traits::invoke::{__invoke_Lambda_ref_ExternMacro_ptr_ref_ExternMacro_ptr_, __invoke___identity_ref};
use crate::src::torque::declarable::ExternMacro;
use crate::src::torque::rust_generator::NameOverloads_Lambda_1474;

#[inline]
pub unsafe fn __upper_bound_5a51(
    mut __first: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
    __value: *const *const ExternMacro,
    __comp: *mut NameOverloads_Lambda_1474,
    __proj: *mut __identity,
) -> __wrap_iter<*mut *const ExternMacro> {
    let mut len: isize = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<*const ExternMacro>(__first, __last);
    while len != 0 {
        let half_len: isize = __half_positive(len);
        let mut mid: __wrap_iter<*mut *const ExternMacro> =
            _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_f965f::<*const ExternMacro>(__first, half_len);
        if __invoke_Lambda_ref_ExternMacro_ptr_ref_ExternMacro_ptr_(
            __comp,
            *__value,
            *__invoke___identity_ref::<*mut *const ExternMacro>(*__proj, mid.op_deref()),
        ) {
            len = half_len;
        } else {
            __first = *__wrap_iter::<*mut *const ExternMacro>::__Cr_op_inc_0be8d(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}
