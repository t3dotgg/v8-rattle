//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/min_element.h

use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__algorithm::ranges_max_element::__max_element_call_isize_array_ref_identity_less_Lambda;
use crate::lib::__functional::identity::{__identity, identity};
use crate::lib::__functional::ranges_operations::less;
use crate::lib::__type_traits::invoke::{__invoke___identity_ref, __invoke_identity_ref};
use crate::src::copies::lib::__type_traits::invoke::{
    __invoke_Lambda_ref_isize_ref_isize_ref, __invoke___less_ref_u8_ref_u8_ref, __invoke_less_ref_isize_ref_isize_ref,
};

#[inline]
pub unsafe fn __min_element_Lambda_isize_ptr_9de4(
    mut __first: *mut isize,
    __last: *mut isize,
    __comp: *mut __max_element_call_isize_array_ref_identity_less_Lambda,
    __proj: identity,
) -> *mut isize {
    if __first == __last {
        return __first;
    }
    let mut i = __first;
    while {
        i = i.add(1);
        i
    } != __last
    {
        if __invoke_Lambda_ref_isize_ref_isize_ref(
            __comp,
            *__invoke_identity_ref::<*mut isize>(__proj, i),
            *__invoke_identity_ref::<*mut isize>(__proj, __first),
        ) {
            __first = i;
        }
    }
    __first
}

#[inline]
pub unsafe fn __min_element___less_ref_3011(
    mut __first: *const u8,
    __last: *const u8,
    __comp: __Cr___less_9257e,
    __proj: __identity,
) -> *const u8 {
    if __first == __last {
        return __first;
    }
    let mut i = __first;
    while {
        i = i.add(1);
        i
    } != __last
    {
        if __invoke___less_ref_u8_ref_u8_ref(
            __comp,
            *__invoke___identity_ref::<*const u8>(__proj, i),
            *__invoke___identity_ref::<*const u8>(__proj, __first),
        ) {
            __first = i;
        }
    }
    __first
}

#[inline]
pub unsafe fn __min_element_less_isize_ptr_3872(
    mut __first: *mut isize,
    __last: *mut isize,
    __comp: less,
    __proj: identity,
) -> *mut isize {
    if __first == __last {
        return __first;
    }
    let mut i = __first;
    while {
        i = i.add(1);
        i
    } != __last
    {
        if __invoke_less_ref_isize_ref_isize_ref(
            __comp,
            *__invoke_identity_ref::<*mut isize>(__proj, i),
            *__invoke_identity_ref::<*mut isize>(__proj, __first),
        ) {
            __first = i;
        }
    }
    __first
}

#[inline]
pub unsafe fn __min_element___less_ref_8b44(
    __first: *const u8,
    __last: *const u8,
    __comp: __Cr___less_9257e,
) -> *const u8 {
    let proj: __identity = rt::zeroed!(__identity);
    __min_element___less_ref_3011(__first, __last, __comp, proj)
}

#[inline]
pub unsafe fn min_element_const_u8_ptr___less(
    __first: *const u8,
    __last: *const u8,
    __comp: __Cr___less_9257e,
) -> *const u8 {
    __min_element___less_ref_8b44(__first, __last, __comp)
}

#[inline]
pub unsafe fn min_element_const_u8_ptr(__first: *const u8, __last: *const u8) -> *const u8 {
    min_element_const_u8_ptr___less(__first, __last, rt::zeroed!(__Cr___less_9257e))
}
