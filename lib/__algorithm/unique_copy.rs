//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unique_copy.h

use crate::lib::__iterator::back_insert_iterator::back_insert_iterator_string;
use crate::lib::__iterator::wrap_iter::__wrap_iter_i8_ptr;
use crate::src::torque::copies::lib::__algorithm::in_out_result::__in_out_result_2c1a;
use crate::src::torque::copies::lib::__iterator::wrap_iter::op_eq___wrap_iter_i8_ptr_ref;
use crate::src::torque::implementation_visitor::FormatAssertSource_Lambda_1373;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __reread_from_input_tag {
    pub _empty: u8,
}

#[inline]
pub unsafe fn __unique_copy_2a95(
    mut __first: __wrap_iter_i8_ptr,
    __last: __wrap_iter_i8_ptr,
    mut __result: back_insert_iterator_string,
    __pred: *mut FormatAssertSource_Lambda_1373,
    p5: __reread_from_input_tag,
) -> __in_out_result_2c1a {
    if !op_eq___wrap_iter_i8_ptr_ref(__first, __last) {
        let mut i = __first;
        back_insert_iterator_string::__Cr_op_assign_i8_ref_d5c97(
            back_insert_iterator_string::__Cr_op_deref_eea82(&raw mut __result),
            *i.__Cr_op_deref_const_4a3bd(),
        );
        while !{
            let p_2 = __wrap_iter_i8_ptr::__Cr_op_inc_1e9c2(&raw mut __first) as *const __wrap_iter_i8_ptr;
            op_eq___wrap_iter_i8_ptr_ref(*p_2, __last)
        } {
            if !FormatAssertSource_Lambda_1373::call(
                __pred,
                *i.__Cr_op_deref_const_4a3bd(),
                *__first.__Cr_op_deref_const_4a3bd(),
            ) {
                back_insert_iterator_string::__Cr_op_assign_i8_ref_d5c97(
                    back_insert_iterator_string::__Cr_op_deref_eea82(&raw mut __result),
                    *__first.__Cr_op_deref_const_4a3bd(),
                );
                i = __first;
            }
        }
    }
    __in_out_result_2c1a { __in_: __first, __out_: __result }
}

#[inline]
pub unsafe fn unique_copy_1eb8(
    __first: __wrap_iter_i8_ptr,
    __last: __wrap_iter_i8_ptr,
    __result: back_insert_iterator_string,
    mut __pred: FormatAssertSource_Lambda_1373,
) -> back_insert_iterator_string {
    __unique_copy_2a95(__first, __last, __result, &raw mut __pred, rt::zeroed!(__reread_from_input_tag)).__out_
}
