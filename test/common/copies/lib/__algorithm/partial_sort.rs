//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/partial_sort.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__utility::pair::pair;
use crate::test_::common::copies::lib::__algorithm::make_heap::{__make_heap_4588, __make_heap_7843, __make_heap_8193};
use crate::test_::common::copies::lib::__algorithm::sift_down::{__sift_down_016c, __sift_down_078c, __sift_down_f08c};
use crate::test_::common::copies::lib::__algorithm::sort_heap::{__sort_heap_7c16, __sort_heap_af00, __sort_heap_e22b};
use crate::tools::wasm::module_inspector::{
    InstructionStatistics_Entry, InstructionStatistics_WriteTo_Lambda_148, InstructionStatistics_WriteTo_Lambda_205,
};

#[inline]
pub unsafe fn __partial_sort_impl_727c(
    __first: *mut InstructionStatistics_Entry,
    __middle: *mut InstructionStatistics_Entry,
    __last: *mut InstructionStatistics_Entry,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_148,
) -> *mut InstructionStatistics_Entry {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut InstructionStatistics_Entry>(__middle, __last);
    }
    __make_heap_4588(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if InstructionStatistics_WriteTo_Lambda_148::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<InstructionStatistics_Entry>(i, __first);
            __sift_down_f08c(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_af00(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_f986(
    __first: *mut pair<i32, i32>,
    __middle: *mut pair<i32, i32>,
    __last: *mut pair<i32, i32>,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_205,
) -> *mut pair<i32, i32> {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut pair<i32, i32>>(__middle, __last);
    }
    __make_heap_8193(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if InstructionStatistics_WriteTo_Lambda_205::call(
            __comp,
            pair::<i32, u32>::__Cr_new_T_177_cd3c3(*i),
            pair::<i32, u32>::__Cr_new_T_177_cd3c3(*__first),
        ) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_807f5::<i32, i32>(i, __first);
            __sift_down_016c(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_7c16(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_aaae(
    __first: *mut pair<u32, u32>,
    __middle: *mut pair<u32, u32>,
    __last: *mut pair<u32, u32>,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
) -> *mut pair<u32, u32> {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut pair<u32, u32>>(__middle, __last);
    }
    __make_heap_7843(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(rt::same_bytes(*i), rt::same_bytes(*__first)) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_807f5::<u32, u32>(i, __first);
            __sift_down_078c(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_e22b(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_aedf(
    __first: *mut InstructionStatistics_Entry,
    __middle: *mut InstructionStatistics_Entry,
    __last: *mut InstructionStatistics_Entry,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_148,
) -> *mut InstructionStatistics_Entry {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut InstructionStatistics_Entry>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_727c(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_21b9(
    __first: *mut pair<i32, i32>,
    __middle: *mut pair<i32, i32>,
    __last: *mut pair<i32, i32>,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_205,
) -> *mut pair<i32, i32> {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut pair<i32, i32>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_f986(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_a980(
    __first: *mut pair<u32, u32>,
    __middle: *mut pair<u32, u32>,
    __last: *mut pair<u32, u32>,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
) -> *mut pair<u32, u32> {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut pair<u32, u32>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_aaae(__first, __middle, __last, __comp);
    last_iter
}
