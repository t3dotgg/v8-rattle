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
use crate::lib::__iterator::wrap_iter::__wrap_iter_usize_ptr;
use crate::src::torque::copies::lib::__iterator::wrap_iter::op_eq___wrap_iter_usize_ptr_ref;
use crate::src::torque::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_usize_ref_usize_ref_Lambda_ref_usize_ref_usize_ref_88_1cc30,
    __Cr___invoke_Lambda_ref_usize_ref_usize_ref_Lambda_ref_usize_ref_usize_ref_88_81919,
    __invoke___identity_ref_usize_ref,
};
use crate::src::torque::implementation_visitor::{
    ImplementationVisitor_LookupCallable_vector_Declarable_ptr_Lambda,
    ImplementationVisitor_LookupCallable_vector_Method_ptr_Lambda,
};

#[inline]
pub unsafe fn __min_element_Lambda_ref_ccc7(
    mut __first: __wrap_iter_usize_ptr,
    __last: __wrap_iter_usize_ptr,
    __comp: *mut ImplementationVisitor_LookupCallable_vector_Method_ptr_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_usize_ptr {
    if op_eq___wrap_iter_usize_ptr_ref(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !{
        let p_1 = __wrap_iter_usize_ptr::__Cr_op_inc_4ab09(&raw mut i) as *const __wrap_iter_usize_ptr;
        op_eq___wrap_iter_usize_ptr_ref(*p_1, __last)
    } {
        if rt::ok!(__Cr___invoke_Lambda_ref_usize_ref_usize_ref_Lambda_ref_usize_ref_usize_ref_88_1cc30(
            __comp,
            *__invoke___identity_ref_usize_ref(*__proj, i.__Cr_op_deref_const_b9ac3()),
            *__invoke___identity_ref_usize_ref(*__proj, __first.__Cr_op_deref_const_b9ac3())
        )) {
            __first = i;
        }
    }
    __first
}

#[inline]
pub unsafe fn __min_element_Lambda_ref_5b83(
    mut __first: __wrap_iter_usize_ptr,
    __last: __wrap_iter_usize_ptr,
    __comp: *mut ImplementationVisitor_LookupCallable_vector_Declarable_ptr_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_usize_ptr {
    if op_eq___wrap_iter_usize_ptr_ref(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !{
        let p_1 = __wrap_iter_usize_ptr::__Cr_op_inc_4ab09(&raw mut i) as *const __wrap_iter_usize_ptr;
        op_eq___wrap_iter_usize_ptr_ref(*p_1, __last)
    } {
        if rt::ok!(__Cr___invoke_Lambda_ref_usize_ref_usize_ref_Lambda_ref_usize_ref_usize_ref_88_81919(
            __comp,
            *__invoke___identity_ref_usize_ref(*__proj, i.__Cr_op_deref_const_b9ac3()),
            *__invoke___identity_ref_usize_ref(*__proj, __first.__Cr_op_deref_const_b9ac3())
        )) {
            __first = i;
        }
    }
    __first
}

#[inline]
pub unsafe fn __min_element_Lambda_ref_197f(
    __first: __wrap_iter_usize_ptr,
    __last: __wrap_iter_usize_ptr,
    __comp: *mut ImplementationVisitor_LookupCallable_vector_Declarable_ptr_Lambda,
) -> __wrap_iter_usize_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    rt::ok!(__min_element_Lambda_ref_5b83(__first, __last, __comp, &raw mut proj))
}

#[inline]
pub unsafe fn __min_element_Lambda_ref_859e(
    __first: __wrap_iter_usize_ptr,
    __last: __wrap_iter_usize_ptr,
    __comp: *mut ImplementationVisitor_LookupCallable_vector_Method_ptr_Lambda,
) -> __wrap_iter_usize_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    rt::ok!(__min_element_Lambda_ref_ccc7(__first, __last, __comp, &raw mut proj))
}

#[inline]
pub unsafe fn __Cr_min_element___wrap_iter_usize_ptr_Lambda___wrap_iter_usize_ptr___wrap_iter_usize_ptr_Lam_21ddd(
    __first: __wrap_iter_usize_ptr,
    __last: __wrap_iter_usize_ptr,
    mut __comp: ImplementationVisitor_LookupCallable_vector_Method_ptr_Lambda,
) -> __wrap_iter_usize_ptr {
    rt::ok!(__min_element_Lambda_ref_859e(__first, __last, &raw mut __comp))
}

#[inline]
pub unsafe fn __Cr_min_element___wrap_iter_usize_ptr_Lambda___wrap_iter_usize_ptr___wrap_iter_usize_ptr_Lam_a12ef(
    __first: __wrap_iter_usize_ptr,
    __last: __wrap_iter_usize_ptr,
    mut __comp: ImplementationVisitor_LookupCallable_vector_Declarable_ptr_Lambda,
) -> __wrap_iter_usize_ptr {
    rt::ok!(__min_element_Lambda_ref_197f(__first, __last, &raw mut __comp))
}
