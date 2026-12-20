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
use crate::lib::__type_traits::invoke::{__invoke_Lambda_ref_ExternMacro_ptr_ref_ExternMacro_ptr_, __invoke___identity_ref};
use crate::src::torque::declarable::ExternMacro;
use crate::src::torque::rust_generator::NameOverloads_Lambda_1474;

#[inline]
pub unsafe fn __lower_bound_bisecting_dff8(
    mut __first: __wrap_iter<*mut *const ExternMacro>,
    __value: *const *const ExternMacro,
    mut __len: isize,
    __comp: *mut NameOverloads_Lambda_1474,
    __proj: *mut __identity,
) -> __wrap_iter<*mut *const ExternMacro> {
    while __len != 0 {
        let l2: isize = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<*const ExternMacro>(&raw mut m, l2);
        if __invoke_Lambda_ref_ExternMacro_ptr_ref_ExternMacro_ptr_(
            __comp,
            *__invoke___identity_ref::<*mut *const ExternMacro>(*__proj, m.op_deref()),
            *__value,
        ) {
            __first = *__wrap_iter::<*mut *const ExternMacro>::__Cr_op_inc_0be8d(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_db3e(
    __first: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
    __value: *const *const ExternMacro,
    __comp: *mut NameOverloads_Lambda_1474,
    __proj: *mut __identity,
) -> __wrap_iter<*mut *const ExternMacro> {
    let dist: isize = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<*const ExternMacro>(__first, __last);
    __lower_bound_bisecting_dff8(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn lower_bound_e4fb(
    __first: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
    __value: *const *const ExternMacro,
    mut __comp: NameOverloads_Lambda_1474,
) -> __wrap_iter<*mut *const ExternMacro> {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_db3e(__first, __last, __value, &raw mut __comp, &raw mut proj)
}
