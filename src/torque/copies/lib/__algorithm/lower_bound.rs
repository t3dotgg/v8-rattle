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
use crate::src::torque::copies::lib::__algorithm::half_positive::__half_positive_isize_0;
use crate::src::torque::copies::lib::__iterator::wrap_iter::__wrap_iter_ExternMacro_ptr_ptr;
use crate::src::torque::copies::lib::__type_traits::invoke::{__invoke_Lambda_ref_55d3, __invoke___identity_ref_8643};
use crate::src::torque::declarable::ExternMacro;
use crate::src::torque::rust_generator::NameOverloads_Lambda_1474;

#[inline]
pub unsafe fn __lower_bound_bisecting_dff8(
    mut __first: __wrap_iter_ExternMacro_ptr_ptr,
    __value: *const *const ExternMacro,
    mut __len: isize,
    __comp: *mut NameOverloads_Lambda_1474,
    __proj: *mut __identity,
) -> __wrap_iter_ExternMacro_ptr_ptr {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_c878(&raw mut m, l2);
        if __invoke_Lambda_ref_55d3(__comp, *__invoke___identity_ref_8643(*__proj, m.op_deref()), *__value) {
            __first = *__wrap_iter_ExternMacro_ptr_ptr::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_db3e(
    __first: __wrap_iter_ExternMacro_ptr_ptr,
    __last: __wrap_iter_ExternMacro_ptr_ptr,
    __value: *const *const ExternMacro,
    __comp: *mut NameOverloads_Lambda_1474,
    __proj: *mut __identity,
) -> __wrap_iter_ExternMacro_ptr_ptr {
    let dist = _IterOps__ClassicAlgPolicy::distance___wrap_iter_ExternMacro_ptr_ptr(__first, __last);
    __lower_bound_bisecting_dff8(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn lower_bound_e4fb(
    __first: __wrap_iter_ExternMacro_ptr_ptr,
    __last: __wrap_iter_ExternMacro_ptr_ptr,
    __value: *const *const ExternMacro,
    mut __comp: NameOverloads_Lambda_1474,
) -> __wrap_iter_ExternMacro_ptr_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_db3e(__first, __last, __value, &raw mut __comp, &raw mut proj)
}
