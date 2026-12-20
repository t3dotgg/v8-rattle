//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/make_heap.h

use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::string::basic_string;
use crate::src::torque::copies::lib::__algorithm::sift_down::{__sift_down_9c0a, __sift_down_c1be};
use crate::src::torque::types::ObjectSlotKind;

#[inline]
pub unsafe fn __make_heap_b9ed(
    __first: *mut basic_string<i8>,
    __last: *mut basic_string<i8>,
    __comp: *mut __Cr___less_9257e,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_9c0a(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_bd90(
    __first: *mut ObjectSlotKind,
    __last: *mut ObjectSlotKind,
    __comp: *mut __Cr___less_9257e,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_c1be(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}
