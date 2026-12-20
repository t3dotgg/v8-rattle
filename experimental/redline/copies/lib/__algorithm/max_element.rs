//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/max_element.h

use crate::experimental::redline::commands::mutate_command::Evaluator_PrintAudit_Lambda;
use crate::experimental::redline::copies::lib::map::{__map_const_iterator_dc4b, op_ne___map_const_iterator_dc4b_ref};

#[inline]
pub unsafe fn __max_element_Lambda_ref_b519(
    mut __first: __map_const_iterator_dc4b,
    __last: __map_const_iterator_dc4b,
    __comp: *mut Evaluator_PrintAudit_Lambda,
) -> __map_const_iterator_dc4b {
    if op_ne___map_const_iterator_dc4b_ref(__first, __last) {
        let mut i = __first;
        while {
            let p_1 = __map_const_iterator_dc4b::op_inc(&raw mut i) as *const __map_const_iterator_dc4b;
            op_ne___map_const_iterator_dc4b_ref(*p_1, __last)
        } {
            if Evaluator_PrintAudit_Lambda::call_2156(
                __comp,
                __map_const_iterator_dc4b::op_deref(&raw const __first),
                __map_const_iterator_dc4b::op_deref(&raw const i),
            ) {
                __first = i;
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn max_element_07c8(
    __first: __map_const_iterator_dc4b,
    __last: __map_const_iterator_dc4b,
    mut __comp: Evaluator_PrintAudit_Lambda,
) -> __map_const_iterator_dc4b {
    __max_element_Lambda_ref_b519(__first, __last, &raw mut __comp)
}
