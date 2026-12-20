//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/make_heap.h

use crate::experimental::redline::copies::lib::__algorithm::sift_down::{__sift_down_238f, __sift_down_b259};
use crate::experimental::redline::core_::tunable::{Tunable, TunableRegistry_All_Lambda};
use crate::experimental::redline::minimizer::minimizer::DataflowReducer_Reduce_Lambda;
use crate::lib::__vector::vector::vector_usize;

#[inline]
pub unsafe fn __make_heap_d8d8(
    __first: *mut *const Tunable,
    __last: *mut *const Tunable,
    __comp: *mut TunableRegistry_All_Lambda,
) {
    let comp_ref: *mut TunableRegistry_All_Lambda = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_238f(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_96b9(
    __first: *mut vector_usize,
    __last: *mut vector_usize,
    __comp: *mut DataflowReducer_Reduce_Lambda,
) {
    let comp_ref: *mut DataflowReducer_Reduce_Lambda = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_b259(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}
