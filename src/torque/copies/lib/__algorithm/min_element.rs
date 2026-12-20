//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/min_element.h

use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__type_traits::invoke::__invoke___identity_ref;
use crate::src::torque::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_usize_ref_usize_ref_Lambda_ref_usize_ref_usize_ref_88_3812c,
    __Cr___invoke_Lambda_ref_usize_ref_usize_ref_Lambda_ref_usize_ref_usize_ref_88_86d41,
};
use crate::src::torque::implementation_visitor::{
    ImplementationVisitor_LookupCallable_vector_Declarable_ptr_Lambda,
    ImplementationVisitor_LookupCallable_vector_Method_ptr_Lambda,
};

#[inline]
pub unsafe fn __min_element_Lambda_ref_619a(
    mut __first: __wrap_iter<*mut usize>,
    __last: __wrap_iter<*mut usize>,
    __comp: *mut ImplementationVisitor_LookupCallable_vector_Method_ptr_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*mut usize> {
    if __Cr_op_eq_T_T_bc68b::<usize>(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !{
        let p_1 = __wrap_iter::<*mut usize>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut usize>;
        __Cr_op_eq_T_T_bc68b::<usize>(*p_1, __last)
    } {
        if rt::ok!(__Cr___invoke_Lambda_ref_usize_ref_usize_ref_Lambda_ref_usize_ref_usize_ref_88_86d41(
            __comp,
            *__invoke___identity_ref::<*mut usize>(*__proj, i.op_deref()),
            *__invoke___identity_ref::<*mut usize>(*__proj, __first.op_deref())
        )) {
            __first = i;
        }
    }
    __first
}

#[inline]
pub unsafe fn __min_element_Lambda_ref_5b28(
    mut __first: __wrap_iter<*mut usize>,
    __last: __wrap_iter<*mut usize>,
    __comp: *mut ImplementationVisitor_LookupCallable_vector_Declarable_ptr_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*mut usize> {
    if __Cr_op_eq_T_T_bc68b::<usize>(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !{
        let p_1 = __wrap_iter::<*mut usize>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut usize>;
        __Cr_op_eq_T_T_bc68b::<usize>(*p_1, __last)
    } {
        if rt::ok!(__Cr___invoke_Lambda_ref_usize_ref_usize_ref_Lambda_ref_usize_ref_usize_ref_88_3812c(
            __comp,
            *__invoke___identity_ref::<*mut usize>(*__proj, i.op_deref()),
            *__invoke___identity_ref::<*mut usize>(*__proj, __first.op_deref())
        )) {
            __first = i;
        }
    }
    __first
}

#[inline]
pub unsafe fn __min_element_Lambda_ref_02a1(
    __first: __wrap_iter<*mut usize>,
    __last: __wrap_iter<*mut usize>,
    __comp: *mut ImplementationVisitor_LookupCallable_vector_Method_ptr_Lambda,
) -> __wrap_iter<*mut usize> {
    let mut proj: __identity = rt::zeroed!(__identity);
    rt::ok!(__min_element_Lambda_ref_619a(__first, __last, __comp, &raw mut proj))
}

#[inline]
pub unsafe fn __min_element_Lambda_ref_cd34(
    __first: __wrap_iter<*mut usize>,
    __last: __wrap_iter<*mut usize>,
    __comp: *mut ImplementationVisitor_LookupCallable_vector_Declarable_ptr_Lambda,
) -> __wrap_iter<*mut usize> {
    let mut proj: __identity = rt::zeroed!(__identity);
    rt::ok!(__min_element_Lambda_ref_5b28(__first, __last, __comp, &raw mut proj))
}

#[inline]
pub unsafe fn __Cr_min_element___wrap_iter_usize_ptr_Lambda___wrap_iter_usize_ptr___wrap_iter_usize_ptr_Lam_f1391(
    __first: __wrap_iter<*mut usize>,
    __last: __wrap_iter<*mut usize>,
    mut __comp: ImplementationVisitor_LookupCallable_vector_Declarable_ptr_Lambda,
) -> __wrap_iter<*mut usize> {
    rt::ok!(__min_element_Lambda_ref_cd34(__first, __last, &raw mut __comp))
}

#[inline]
pub unsafe fn __Cr_min_element___wrap_iter_usize_ptr_Lambda___wrap_iter_usize_ptr___wrap_iter_usize_ptr_Lam_79bf3(
    __first: __wrap_iter<*mut usize>,
    __last: __wrap_iter<*mut usize>,
    mut __comp: ImplementationVisitor_LookupCallable_vector_Method_ptr_Lambda,
) -> __wrap_iter<*mut usize> {
    rt::ok!(__min_element_Lambda_ref_02a1(__first, __last, &raw mut __comp))
}
