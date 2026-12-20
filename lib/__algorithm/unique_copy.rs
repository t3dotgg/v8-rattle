//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unique_copy.h

use crate::lib::__algorithm::in_out_result::__in_out_result_2c1a;
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::string::basic_string;
use crate::src::torque::implementation_visitor::FormatAssertSource_Lambda_1381;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __reread_from_input_tag {
    pub _empty: u8,
}

#[inline]
pub unsafe fn __unique_copy_7afa(
    mut __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    mut __result: back_insert_iterator<basic_string<i8>>,
    __pred: *mut FormatAssertSource_Lambda_1381,
    p5: __reread_from_input_tag,
) -> __in_out_result_2c1a {
    if !__Cr_op_eq_T_T_bc68b::<i8>(__first, __last) {
        let mut i = __first;
        back_insert_iterator::<basic_string<i8>>::__Cr_op_assign_i8_ref_99c2d(
            back_insert_iterator::<basic_string<i8>>::op_deref(&raw mut __result),
            *i.op_deref(),
        );
        while !{
            let p_2 = __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut __first) as *const __wrap_iter<*mut i8>;
            __Cr_op_eq_T_T_bc68b::<i8>(*p_2, __last)
        } {
            if !FormatAssertSource_Lambda_1381::call(__pred, *i.op_deref(), *__first.op_deref()) {
                back_insert_iterator::<basic_string<i8>>::__Cr_op_assign_i8_ref_99c2d(
                    back_insert_iterator::<basic_string<i8>>::op_deref(&raw mut __result),
                    *__first.op_deref(),
                );
                i = __first;
            }
        }
    }
    __in_out_result_2c1a { __in_: __first, __out_: __result }
}

#[inline]
pub unsafe fn unique_copy_51d7(
    __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    __result: back_insert_iterator<basic_string<i8>>,
    mut __pred: FormatAssertSource_Lambda_1381,
) -> back_insert_iterator<basic_string<i8>> {
    __unique_copy_7afa(__first, __last, __result, &raw mut __pred, rt::zeroed!(__reread_from_input_tag)).__out_
}
