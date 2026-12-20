//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/partial_sort.h

use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__utility::pair::pair_const_string_Counter_ptr;
use crate::src::d8::copies::lib::__algorithm::make_heap::__make_heap_6fc5;
use crate::src::d8::copies::lib::__algorithm::sift_down::__sift_down_bde2;
use crate::src::d8::copies::lib::__algorithm::sort_heap::__sort_heap_d59b;
use crate::src::d8::d8::Counter;

#[inline]
pub unsafe fn __partial_sort_impl_91e0(
    __first: *mut pair_const_string_Counter_ptr,
    __middle: *mut pair_const_string_Counter_ptr,
    __last: *mut pair_const_string_Counter_ptr,
    __comp: *mut __Cr___less_9257e,
) -> *mut pair_const_string_Counter_ptr {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut pair_const_string_Counter_ptr>(__middle, __last);
    }
    __make_heap_6fc5(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if (*__comp).call_e7a7(i, __first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_b9b1d::<Counter>(i, __first);
            __sift_down_bde2(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_d59b(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_833c(
    __first: *mut pair_const_string_Counter_ptr,
    __middle: *mut pair_const_string_Counter_ptr,
    __last: *mut pair_const_string_Counter_ptr,
    __comp: *mut __Cr___less_9257e,
) -> *mut pair_const_string_Counter_ptr {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut pair_const_string_Counter_ptr>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_91e0(__first, __middle, __last, __comp);
    last_iter
}
