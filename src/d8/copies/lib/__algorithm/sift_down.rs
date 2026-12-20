//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/sift_down.h

use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__utility::pair::pair_const_string_Counter_ptr;

#[inline]
pub unsafe fn __sift_down_bde2(
    __first: *mut pair_const_string_Counter_ptr,
    __comp: *mut __Cr___less_9257e,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).call_e7a7(__first.offset(child), __first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).call_e7a7(__first.offset(child), __first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    rt::local!(top, pair_const_string_Counter_ptr);
    pair_const_string_Counter_ptr::__Cr_ctor_T_4273f(
        top,
        _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair_const_string_Counter_ptr>(
            __first.offset(__start),
        ),
    );
    let _top = rt::guard(top);
    loop {
        // we are not in heap-order, swap the parent with its largest child
        pair_const_string_Counter_ptr::__Cr_op_assign_T_c1b97(
            __first.offset(__start),
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair_const_string_Counter_ptr>(
                __first.offset(child),
            ),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).call_e7a7(__first.offset(child), __first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if (*__comp).call_e7a7(__first.offset(child), top) {
            break;
        }
    }
    pair_const_string_Counter_ptr::__Cr_op_assign_T_c1b97(__first.offset(__start), top);
}

#[inline]
pub unsafe fn __floyd_sift_down_85e6(
    __first: *mut pair_const_string_Counter_ptr,
    __comp: *mut __Cr___less_9257e,
    __len: isize,
) -> *mut pair_const_string_Counter_ptr {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).call_e7a7(child_i, child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        pair_const_string_Counter_ptr::__Cr_op_assign_T_c1b97(
            hole,
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair_const_string_Counter_ptr>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}
