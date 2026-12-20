//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/sort_heap.h

use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__utility::pair::pair_const_string_Counter_ptr;
use crate::src::d8::copies::lib::__algorithm::pop_heap::__pop_heap_711a;

#[inline]
pub unsafe fn __sort_heap_d59b(
    __first: *mut pair_const_string_Counter_ptr,
    mut __last: *mut pair_const_string_Counter_ptr,
    __comp: *mut __Cr___less_9257e,
) {
    let comp_ref = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_711a(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}
