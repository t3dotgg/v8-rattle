//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/iterator_operations.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__iterator::advance::__Cr_advance_T_isize_65_f86cd;
use crate::lib::__iterator::iterator_traits::bidirectional_iterator_tag;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator_usize_1501};
use crate::test_::unittests::copies::lib::__algorithm::iter_swap::iter_swap_4447;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTestFuzzerImpl_Input;

impl _IterOps__ClassicAlgPolicy {
    /// advance
    #[inline]
    pub unsafe fn advance_594e(__iter: *mut __tree_const_iterator_usize_1501, __count: isize) {
        __Cr_advance_T_isize_65_f86cd::<usize, __Cr___tree_node_c55ed<usize, usize>>(__iter, __count);
    }

    /// iter_swap
    #[inline]
    pub unsafe fn iter_swap_0190(
        __a: __wrap_iter<*mut FuzzTestFuzzerImpl_Input>,
        __b: __wrap_iter<*mut FuzzTestFuzzerImpl_Input>,
    ) {
        iter_swap_4447(__a, __b);
    }

    /// advance with sentinel, a la std::ranges::advance
    #[inline]
    pub unsafe fn __advance_to_c954(
        __iter: *mut __tree_const_iterator_usize_1501,
        __count: isize,
        __sentinel: *const __tree_const_iterator_usize_1501,
    ) -> isize {
        Self::__advance_to_96cb(__iter, __count, __sentinel, rt::zeroed!(bidirectional_iterator_tag))
    }

    /// advance with sentinel, a la std::ranges::advance -- BidirectionalIterator specialization
    #[inline]
    pub unsafe fn __advance_to_96cb(
        __iter: *mut __tree_const_iterator_usize_1501,
        mut __count: isize,
        __sentinel: *const __tree_const_iterator_usize_1501,
        p4: bidirectional_iterator_tag,
    ) -> isize {
        let mut dist: isize = 0;
        if __count >= 0 {
            while dist < __count
                && __Cr_op_ne_T_T_76893::<usize, __Cr___tree_node_c55ed<usize, usize>>(*__iter, *__sentinel)
            {
                __tree_const_iterator_usize_1501::op_inc(__iter);
                dist = dist.wrapping_add(1);
            }
        } else {
            __count = __count.wrapping_neg();
            while dist < __count
                && __Cr_op_ne_T_T_76893::<usize, __Cr___tree_node_c55ed<usize, usize>>(*__iter, *__sentinel)
            {
                __tree_const_iterator_usize_1501::op_dec(__iter);
                dist = dist.wrapping_add(1);
            }
        }
        __count.wrapping_sub(dist)
    }
}
