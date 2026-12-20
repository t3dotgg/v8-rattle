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
use crate::lib::string::basic_string;
use crate::src::torque::copies::lib::__algorithm::pop_heap::{__pop_heap_13c8, __pop_heap_b086};
use crate::src::torque::types::ObjectSlotKind;

#[inline]
pub unsafe fn __sort_heap_2804(
    __first: *mut basic_string<i8>,
    mut __last: *mut basic_string<i8>,
    __comp: *mut __Cr___less_9257e,
) {
    let comp_ref = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_b086(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_7677(
    __first: *mut ObjectSlotKind,
    mut __last: *mut ObjectSlotKind,
    __comp: *mut __Cr___less_9257e,
) {
    let comp_ref = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_13c8(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}
