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
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_const_iterator_663f};
use crate::lib::__utility::pair::pair_const_string_usize;
use crate::lib::map::{__Cr_op_ne_T_T_02a41, __map_const_iterator};
use crate::lib::string::basic_string;
use crate::opaque::__value_type_string_usize;

#[inline]
pub unsafe fn __max_element_Lambda_ref_b519(
    mut __first: __map_const_iterator<__tree_const_iterator_663f>,
    __last: __map_const_iterator<__tree_const_iterator_663f>,
    __comp: *mut Evaluator_PrintAudit_Lambda,
) -> __map_const_iterator<__tree_const_iterator_663f> {
    if __Cr_op_ne_T_T_02a41::<
        basic_string<i8>,
        usize,
        __Cr___tree_node_c55ed<__value_type_string_usize, pair_const_string_usize>,
    >(__first, __last)
    {
        let mut i = __first;
        while __Cr_op_ne_T_T_02a41::<
            basic_string<i8>,
            usize,
            __Cr___tree_node_c55ed<__value_type_string_usize, pair_const_string_usize>,
        >(*__map_const_iterator::<__tree_const_iterator_663f>::op_inc(&raw mut i), __last)
        {
            if Evaluator_PrintAudit_Lambda::call_2156(
                __comp,
                __map_const_iterator::<__tree_const_iterator_663f>::__Cr_op_deref_const_ff0ab(&raw const __first),
                __map_const_iterator::<__tree_const_iterator_663f>::__Cr_op_deref_const_ff0ab(&raw const i),
            ) {
                __first = i;
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn max_element_07c8(
    __first: __map_const_iterator<__tree_const_iterator_663f>,
    __last: __map_const_iterator<__tree_const_iterator_663f>,
    mut __comp: Evaluator_PrintAudit_Lambda,
) -> __map_const_iterator<__tree_const_iterator_663f> {
    __max_element_Lambda_ref_b519(__first, __last, &raw mut __comp)
}
