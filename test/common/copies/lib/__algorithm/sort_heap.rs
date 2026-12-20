//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/sort_heap.h

use crate::lib::__utility::pair::pair_i32_i32;
use crate::src::copies::lib::__utility::pair::pair_u32_u32;
use crate::test_::common::copies::lib::__algorithm::pop_heap::{__pop_heap_05f8, __pop_heap_3d91, __pop_heap_88a6};
use crate::tools::wasm::module_inspector::{
    InstructionStatistics_Entry, InstructionStatistics_WriteTo_Lambda_148, InstructionStatistics_WriteTo_Lambda_205,
};

#[inline]
pub unsafe fn __sort_heap_af00(
    __first: *mut InstructionStatistics_Entry,
    mut __last: *mut InstructionStatistics_Entry,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_148,
) {
    let comp_ref: *mut InstructionStatistics_WriteTo_Lambda_148 = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_3d91(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_7c16(
    __first: *mut pair_i32_i32,
    mut __last: *mut pair_i32_i32,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_205,
) {
    let comp_ref: *mut InstructionStatistics_WriteTo_Lambda_205 = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_05f8(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_e22b(
    __first: *mut pair_u32_u32,
    mut __last: *mut pair_u32_u32,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(usize, usize) -> bool> = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_88a6(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}
