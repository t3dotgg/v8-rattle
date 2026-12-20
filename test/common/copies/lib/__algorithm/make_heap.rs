//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/make_heap.h

use crate::lib::__utility::pair::pair_i32_i32;
use crate::src::copies::lib::__utility::pair::pair_u32_u32;
use crate::test_::common::copies::lib::__algorithm::sift_down::{__sift_down_016c, __sift_down_078c, __sift_down_f08c};
use crate::tools::wasm::module_inspector::{
    InstructionStatistics_Entry, InstructionStatistics_WriteTo_Lambda_148, InstructionStatistics_WriteTo_Lambda_205,
};

#[inline]
pub unsafe fn __make_heap_4588(
    __first: *mut InstructionStatistics_Entry,
    __last: *mut InstructionStatistics_Entry,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_148,
) {
    let comp_ref: *mut InstructionStatistics_WriteTo_Lambda_148 = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_f08c(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_8193(
    __first: *mut pair_i32_i32,
    __last: *mut pair_i32_i32,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_205,
) {
    let comp_ref: *mut InstructionStatistics_WriteTo_Lambda_205 = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_016c(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_7843(
    __first: *mut pair_u32_u32,
    __last: *mut pair_u32_u32,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(usize, usize) -> bool> = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_078c(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}
