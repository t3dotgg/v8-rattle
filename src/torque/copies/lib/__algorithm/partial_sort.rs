//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/partial_sort.h

use crate::lib::__algorithm::comp::__less;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::string::string;
use crate::src::torque::copies::lib::__algorithm::make_heap::{__make_heap_b9ed, __make_heap_bd90};
use crate::src::torque::copies::lib::__algorithm::sift_down::{__sift_down_9c0a, __sift_down_c1be};
use crate::src::torque::copies::lib::__algorithm::sort_heap::{__sort_heap_2804, __sort_heap_7677};
use crate::src::torque::types::ObjectSlotKind;

#[inline]
pub unsafe fn __partial_sort_impl_86d7(
    __first: *mut string,
    __middle: *mut string,
    __last: *mut string,
    __comp: *mut __less,
) -> *mut string {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::__Cr_next_string_ptr_string_ptr_string_ptr_143_6a372(__middle, __last);
    }
    __make_heap_b9ed(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(i, __first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_string_ptr_ref_string_ptr_ref_string_ptr_ref_string_ptr_ref_137_29873(i, __first);
            __sift_down_9c0a(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_2804(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_e5f2(
    __first: *mut ObjectSlotKind,
    __middle: *mut ObjectSlotKind,
    __last: *mut ObjectSlotKind,
    __comp: *mut __less,
) -> *mut ObjectSlotKind {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_ObjectSlotKind_ptr(__middle, __last);
    }
    __make_heap_bd90(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if (*__comp).call_ObjectSlotKind_ObjectSlotKind(*i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_1e5d(i, __first);
            __sift_down_c1be(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_7677(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_1239(
    __first: *mut string,
    __middle: *mut string,
    __last: *mut string,
    __comp: *mut __less,
) -> *mut string {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::__Cr_next_string_ptr_string_ptr_string_ptr_143_6a372(__middle, __last);
    }
    let last_iter = __partial_sort_impl_86d7(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_c611(
    __first: *mut ObjectSlotKind,
    __middle: *mut ObjectSlotKind,
    __last: *mut ObjectSlotKind,
    __comp: *mut __less,
) -> *mut ObjectSlotKind {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_ObjectSlotKind_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_e5f2(__first, __middle, __last, __comp);
    last_iter
}
