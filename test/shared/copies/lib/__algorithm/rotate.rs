//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/rotate.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__iterator::iterator_traits::random_access_iterator_tag;
use crate::src::copies::lib::__utility::pair::pair_i8_ptr_i8_ptr;
use crate::test_::shared::copies::lib::__algorithm::move_::__move_e69e;
use crate::test_::shared::copies::lib::__algorithm::move_backward::__move_backward_96ec;
use crate::test_::shared::copies::lib::__algorithm::swap_ranges::__swap_ranges_d508;

#[inline]
pub unsafe fn __rotate_left__ClassicAlgPolicy_i8_ptr(__first: *mut i8, __last: *mut i8) -> *mut i8 {
    let tmp = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_i8_ptr_ref_0_i8_ptr_ref_117_57b1b(__first);
    let lm1 = __move_e69e(_IterOps__ClassicAlgPolicy::next_i8_ptr_ref(__first, 1), __last, __first).__out_;
    *lm1 = tmp;
    lm1
}

#[inline]
pub unsafe fn __rotate_right__ClassicAlgPolicy_i8_ptr(__first: *mut i8, __last: *mut i8) -> *mut i8 {
    let lm1 = _IterOps__ClassicAlgPolicy::prev_i8_ptr_ref(__last, 1);
    let tmp = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_i8_ptr_ref_0_i8_ptr_ref_117_57b1b(lm1);
    let fp1 = __move_backward_96ec(__first, lm1, __last).__out_;
    *__first = tmp;
    fp1
}

#[inline]
pub unsafe fn __rotate_random_access__ClassicAlgPolicy_i8_ptr_i8_ptr(
    mut __first: *mut i8,
    __middle: *mut i8,
    __sent: *mut i8,
) -> *mut i8 {
    let mut left = _IterOps__ClassicAlgPolicy::distance_i8_ptr(__first, __middle);
    let mut right = _IterOps__ClassicAlgPolicy::distance_i8_ptr(__middle, __sent);
    let last: *mut i8 = __first.offset(right);
    let mut min_len: isize = left.min(right);
    while min_len > 0 {
        if left <= right {
            loop {
                __swap_ranges_d508(__first, __first.offset(left), __first.offset(left));
                __first = __first.offset(left);
                right = right.wrapping_sub(left);
                if left > right {
                    break;
                }
            }
            min_len = right;
        } else {
            loop {
                __swap_ranges_d508(
                    __first.offset(left.wrapping_sub(right)),
                    __first.offset(left),
                    __first.offset(left),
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
pub unsafe fn __rotate_impl__ClassicAlgPolicy_i8_ptr(
    __first: *mut i8,
    __middle: *mut i8,
    __last: *mut i8,
    p4: random_access_iterator_tag,
) -> *mut i8 {
    if _IterOps__ClassicAlgPolicy::next_i8_ptr_ref(__first, 1) == __middle {
        return __rotate_left__ClassicAlgPolicy_i8_ptr(__first, __last);
    }
    if _IterOps__ClassicAlgPolicy::next_i8_ptr_ref(__middle, 1) == __last {
        return __rotate_right__ClassicAlgPolicy_i8_ptr(__first, __last);
    }
    __rotate_random_access__ClassicAlgPolicy_i8_ptr_i8_ptr(__first, __middle, __last)
}

#[inline]
pub unsafe fn __rotate__ClassicAlgPolicy_i8_ptr_i8_ptr(
    __first: *mut i8,
    __middle: *mut i8,
    __last: *mut i8,
) -> pair_i8_ptr_i8_ptr {
    let last_iter = _IterOps__ClassicAlgPolicy::__Cr_next_i8_ptr_i8_ptr_i8_ptr_143_53e8d(__middle, __last);
    if __first == __middle {
        return pair_i8_ptr_i8_ptr::new_i8_ptr_ref_i8_ptr_ref_0(last_iter, last_iter);
    }
    if __middle == __last {
        return pair_i8_ptr_i8_ptr::new_i8_ptr_i8_ptr_0(__first, last_iter);
    }
    let result =
        __rotate_impl__ClassicAlgPolicy_i8_ptr(__first, __middle, last_iter, rt::zeroed!(random_access_iterator_tag));
    pair_i8_ptr_i8_ptr::new_i8_ptr_i8_ptr_0(result, last_iter)
}

#[inline]
pub unsafe fn rotate_i8_ptr(__first: *mut i8, __middle: *mut i8, __last: *mut i8) -> *mut i8 {
    __rotate__ClassicAlgPolicy_i8_ptr_i8_ptr(__first, __middle, __last).first
}
