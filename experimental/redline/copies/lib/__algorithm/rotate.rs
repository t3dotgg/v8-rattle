//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/rotate.h

use crate::experimental::redline::copies::lib::__algorithm::move_::__move_8bd1;
use crate::experimental::redline::copies::lib::__algorithm::move_backward::__move_backward_09fb;
use crate::experimental::redline::copies::lib::__algorithm::swap_ranges::__swap_ranges_2d7d;
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_pair_Slot_Statement_ptr_ptr, op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref,
};
use crate::experimental::redline::copies::lib::__utility::pair::pair_e84d;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__iterator::iterator_traits::random_access_iterator_tag;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_u32_ptr, op_eq___wrap_iter_u32_ptr_ref};
use crate::src::copies::lib::__utility::pair::pair_f3c4;

#[inline]
pub unsafe fn __rotate_left_1649(__first: __wrap_iter_u32_ptr, __last: __wrap_iter_u32_ptr) -> __wrap_iter_u32_ptr {
    let tmp = *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_u32_ptr_ref_0(__first);
    let lm1 = __move_8bd1(_IterOps__ClassicAlgPolicy::next___wrap_iter_u32_ptr_ref(__first, 1), __last, __first).__out_;
    *lm1.op_deref() = tmp;
    lm1
}

#[inline]
pub unsafe fn __rotate_right_3616(__first: __wrap_iter_u32_ptr, __last: __wrap_iter_u32_ptr) -> __wrap_iter_u32_ptr {
    let lm1 = _IterOps__ClassicAlgPolicy::prev___wrap_iter_u32_ptr_ref(__last, 1);
    let tmp = *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_u32_ptr_ref_0(lm1);
    let fp1 = __move_backward_09fb(__first, lm1, __last).__out_;
    *__first.op_deref() = tmp;
    fp1
}

#[inline]
pub unsafe fn __rotate_forward_e4fd(
    mut __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    mut __middle: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last: __wrap_iter_pair_Slot_Statement_ptr_ptr,
) -> __wrap_iter_pair_Slot_Statement_ptr_ptr {
    let mut i = __middle;
    loop {
        _IterOps__ClassicAlgPolicy::iter_swap_95e2(__first, i);
        __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut __first);
        let p_1 = __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut i)
            as *const __wrap_iter_pair_Slot_Statement_ptr_ptr;
        if op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(*p_1, __last) {
            break;
        }
        if op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(__first, __middle) {
            __middle = i;
        }
    }
    let r = __first;
    if !op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(__first, __middle) {
        i = __middle;
        loop {
            _IterOps__ClassicAlgPolicy::iter_swap_95e2(__first, i);
            __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut __first);
            let p_3 = __wrap_iter_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut i)
                as *const __wrap_iter_pair_Slot_Statement_ptr_ptr;
            if op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(*p_3, __last) {
                if op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(__first, __middle) {
                    break;
                }
                i = __middle;
            } else if op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(__first, __middle) {
                __middle = i;
            }
        }
    }
    r
}

#[inline]
pub unsafe fn __rotate_random_access_7b2e(
    mut __first: __wrap_iter_u32_ptr,
    __middle: __wrap_iter_u32_ptr,
    __sent: __wrap_iter_u32_ptr,
) -> __wrap_iter_u32_ptr {
    let mut left = _IterOps__ClassicAlgPolicy::distance___wrap_iter_u32_ptr(__first, __middle);
    let mut right = _IterOps__ClassicAlgPolicy::distance___wrap_iter_u32_ptr(__middle, __sent);
    let last: __wrap_iter_u32_ptr = __first.op_add(right);
    let mut min_len: isize = left.min(right);
    while min_len > 0 {
        if left <= right {
            loop {
                __swap_ranges_2d7d(__first, __first.op_add(left), __first.op_add(left));
                __wrap_iter_u32_ptr::op_add_assign(&raw mut __first, left);
                right = right.wrapping_sub(left);
                if left > right {
                    break;
                }
            }
            min_len = right;
        } else {
            loop {
                __swap_ranges_2d7d(
                    __first.op_add(left.wrapping_sub(right)),
                    __first.op_add(left),
                    __first.op_add(left),
                );
                left = left.wrapping_sub(right);
                if left <= right {
                    break;
                }
            }
            min_len = left;
        }
    }
    last
}

#[inline]
pub unsafe fn __rotate_impl_8b9d(
    __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __middle: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    p4: random_access_iterator_tag,
) -> __wrap_iter_pair_Slot_Statement_ptr_ptr {
    __rotate_forward_e4fd(__first, __middle, __last)
}

#[inline]
pub unsafe fn __rotate_impl_87ab(
    __first: __wrap_iter_u32_ptr,
    __middle: __wrap_iter_u32_ptr,
    __last: __wrap_iter_u32_ptr,
    p4: random_access_iterator_tag,
) -> __wrap_iter_u32_ptr {
    if op_eq___wrap_iter_u32_ptr_ref(_IterOps__ClassicAlgPolicy::next___wrap_iter_u32_ptr_ref(__first, 1), __middle) {
        return __rotate_left_1649(__first, __last);
    }
    if op_eq___wrap_iter_u32_ptr_ref(_IterOps__ClassicAlgPolicy::next___wrap_iter_u32_ptr_ref(__middle, 1), __last) {
        return __rotate_right_3616(__first, __last);
    }
    __rotate_random_access_7b2e(__first, __middle, __last)
}

#[inline]
pub unsafe fn __rotate_909a(
    __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __middle: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __last: __wrap_iter_pair_Slot_Statement_ptr_ptr,
) -> pair_e84d {
    let last_iter = _IterOps__ClassicAlgPolicy::next_08c4(__middle, __last);
    if op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(__first, __middle) {
        return pair_e84d::new_ae46(last_iter, last_iter);
    }
    if op_eq___wrap_iter_pair_Slot_Statement_ptr_ptr_ref(__middle, __last) {
        return pair_e84d::new_2b85(__first, last_iter);
    }
    let result = __rotate_impl_8b9d(__first, __middle, last_iter, rt::zeroed!(random_access_iterator_tag));
    pair_e84d::new_2b85(result, last_iter)
}

#[inline]
pub unsafe fn __rotate_ef44(
    __first: __wrap_iter_u32_ptr,
    __middle: __wrap_iter_u32_ptr,
    __last: __wrap_iter_u32_ptr,
) -> pair_f3c4 {
    let last_iter = _IterOps__ClassicAlgPolicy::next___wrap_iter_u32_ptr(__middle, __last);
    if op_eq___wrap_iter_u32_ptr_ref(__first, __middle) {
        return pair_f3c4::new_bb85(last_iter, last_iter);
    }
    if op_eq___wrap_iter_u32_ptr_ref(__middle, __last) {
        return pair_f3c4::new_3898(__first, last_iter);
    }
    let result = __rotate_impl_87ab(__first, __middle, last_iter, rt::zeroed!(random_access_iterator_tag));
    pair_f3c4::new_3898(result, last_iter)
}
