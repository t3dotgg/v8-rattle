//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/sort_heap.h

use crate::experimental::redline::copies::lib::__algorithm::pop_heap::{__pop_heap_1002, __pop_heap_d52a};
use crate::experimental::redline::core_::tunable::{Tunable, TunableRegistry_All_Lambda};
use crate::experimental::redline::minimizer::minimizer::DataflowReducer_Reduce_Lambda;
use crate::lib::__vector::vector::vector_usize;

#[inline]
pub unsafe fn __sort_heap_d793(
    __first: *mut *const Tunable,
    mut __last: *mut *const Tunable,
    __comp: *mut TunableRegistry_All_Lambda,
) {
    let comp_ref: *mut TunableRegistry_All_Lambda = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_1002(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_5ec1(
    __first: *mut vector_usize,
    mut __last: *mut vector_usize,
    __comp: *mut DataflowReducer_Reduce_Lambda,
) {
    let comp_ref: *mut DataflowReducer_Reduce_Lambda = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_d52a(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}
