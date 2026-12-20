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
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__utility::pair::pair_span_const_u8_f2cd;
use crate::src::codegen::handler_table::HandlerTable_LookupReturn_Iterator_;
use crate::src::copies::lib::__algorithm::iter_swap::{iter_swap_65e0, iter_swap_FrameSummary_ptr_fe9c};
use crate::src::copies::lib::__iterator::advance::advance_Iterator__isize_isize_0;
use crate::src::copies::lib::__iterator::distance::__Cr_distance_Iterator__Iterator__Iterator__73_2cc99;
use crate::src::execution::frames::FrameSummary;

impl _IterOps__ClassicAlgPolicy {
    /// advance
    #[inline]
    pub unsafe fn advance_Iterator__isize(__iter: *mut HandlerTable_LookupReturn_Iterator_, __count: isize) {
        advance_Iterator__isize_isize_0(__iter, __count);
    }

    /// distance
    #[inline]
    pub unsafe fn distance_Iterator_(
        __first: HandlerTable_LookupReturn_Iterator_,
        __last: HandlerTable_LookupReturn_Iterator_,
    ) -> isize {
        __Cr_distance_Iterator__Iterator__Iterator__73_2cc99(__first, __last)
    }

    /// iter_swap
    #[inline]
    pub unsafe fn iter_swap_c381(
        __a: __wrap_iter<*mut pair_span_const_u8_f2cd>,
        __b: __wrap_iter<*mut pair_span_const_u8_f2cd>,
    ) {
        iter_swap_65e0(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_3cde(__a: *mut FrameSummary, __b: *mut FrameSummary) {
        iter_swap_FrameSummary_ptr_fe9c(__a, __b);
    }
}
