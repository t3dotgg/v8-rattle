//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unique.h

use crate::lib::__algorithm::comp::__equal_to;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_i8_ptr, __wrap_iter_string_ptr};
use crate::lib::string::string;
use crate::src::copies::lib::__iterator::wrap_iter::{op_eq___wrap_iter_i8_ptr_ref, op_eq___wrap_iter_string_ptr_ref};
use crate::test_::common::copies::lib::__utility::pair::pair_a803;
use crate::test_::unittests::copies::lib::__algorithm::adjacent_find::{__adjacent_find_5070, __adjacent_find_52a8};
use crate::test_::unittests::copies::lib::__utility::pair::pair_afad;

#[inline]
pub unsafe fn __unique_85c2(
    mut __first: __wrap_iter_i8_ptr,
    __last: __wrap_iter_i8_ptr,
    __pred: *mut __equal_to,
) -> pair_afad {
    let proj = rt::room!(__identity);
    __first = __adjacent_find_52a8(__first, __last, *__pred, proj);
    if !op_eq___wrap_iter_i8_ptr_ref(__first, __last) {
        // ...  a  a  ?  ...
        //      f     i
        let mut i = __first;
        __wrap_iter_i8_ptr::__Cr_op_inc_da4c3(&raw mut i);
        while !{
            let p_1 = __wrap_iter_i8_ptr::__Cr_op_inc_da4c3(&raw mut i) as *const __wrap_iter_i8_ptr;
            op_eq___wrap_iter_i8_ptr_ref(*p_1, __last)
        } {
            if !(*__pred).call_i8_i8(*__first.__Cr_op_deref_const_31ed8(), *i.__Cr_op_deref_const_31ed8()) {
                *(*__wrap_iter_i8_ptr::__Cr_op_inc_da4c3(&raw mut __first)).__Cr_op_deref_const_31ed8() =
                    *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_i8_ptr_ref_0(i);
            }
        }
        __wrap_iter_i8_ptr::__Cr_op_inc_da4c3(&raw mut __first);
        return pair_afad::new_9f19(__first, i);
    }
    pair_afad::new_427d(__first, __first)
}

#[inline]
pub unsafe fn __unique_cbb2(
    mut __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    __pred: *mut __equal_to,
) -> pair_a803 {
    let mut proj = rt::room!(__identity);
    __first = __adjacent_find_5070(__first, __last, __pred, &raw mut proj);
    if !op_eq___wrap_iter_string_ptr_ref(__first, __last) {
        // ...  a  a  ?  ...
        //      f     i
        let mut i = __first;
        __wrap_iter_string_ptr::__Cr_op_inc_949d8(&raw mut i);
        while !{
            let p_1 = __wrap_iter_string_ptr::__Cr_op_inc_949d8(&raw mut i) as *const __wrap_iter_string_ptr;
            op_eq___wrap_iter_string_ptr_ref(*p_1, __last)
        } {
            if !(*__pred).call_string_string(__first.__Cr_op_deref_const_52dff(), i.__Cr_op_deref_const_52dff()) {
                let a_3 = _IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_string_ptr_ref_0(i);
                string::__Cr_op_assign_string_ref_7549b(
                    (*__wrap_iter_string_ptr::__Cr_op_inc_949d8(&raw mut __first)).__Cr_op_deref_const_52dff(),
                    a_3,
                );
            }
        }
        __wrap_iter_string_ptr::__Cr_op_inc_949d8(&raw mut __first);
        return pair_a803::new_a12d(__first, i);
    }
    pair_a803::new_6d36(__first, __first)
}

#[inline]
pub unsafe fn unique___wrap_iter_i8_ptr___equal_to(
    __first: __wrap_iter_i8_ptr,
    __last: __wrap_iter_i8_ptr,
    mut __pred: __equal_to,
) -> __wrap_iter_i8_ptr {
    __unique_85c2(__first, __last, &raw mut __pred).first
}

#[inline]
pub unsafe fn unique_77a1(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    mut __pred: __equal_to,
) -> __wrap_iter_string_ptr {
    __unique_cbb2(__first, __last, &raw mut __pred).first
}

#[inline]
pub unsafe fn unique___wrap_iter_i8_ptr(__first: __wrap_iter_i8_ptr, __last: __wrap_iter_i8_ptr) -> __wrap_iter_i8_ptr {
    unique___wrap_iter_i8_ptr___equal_to(__first, __last, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn unique___wrap_iter_string_ptr(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
) -> __wrap_iter_string_ptr {
    unique_77a1(__first, __last, rt::zeroed!(__equal_to))
}
