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
use crate::lib::__algorithm::move_::__Cr___move_T_T_T_111_20087;
use crate::lib::__algorithm::move_backward::__Cr___move_backward_T_T_T_117_a30bb;
use crate::lib::__algorithm::rotate::__Cr___rotate_random_access_T_T_T_91_39adf;
use crate::lib::__iterator::iterator_traits::random_access_iterator_tag;
use crate::lib::__utility::pair::pair;

#[inline]
pub unsafe fn __rotate_left__ClassicAlgPolicy_i8_ptr(__first: *mut i8, __last: *mut i8) -> *mut i8 {
    let tmp = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i8>(__first);
    let lm1 = __Cr___move_T_T_T_111_20087::<i8>(
        _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_e1aa5::<i8>(__first, 1),
        __last,
        __first,
    )
    .__out_;
    *lm1 = tmp;
    lm1
}

#[inline]
pub unsafe fn __rotate_right__ClassicAlgPolicy_i8_ptr(__first: *mut i8, __last: *mut i8) -> *mut i8 {
    let lm1 = _IterOps__ClassicAlgPolicy::__Cr_prev_T_isize_156_0ec8b::<i8>(__last, 1);
    let tmp = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i8>(lm1);
    let fp1 = __Cr___move_backward_T_T_T_117_a30bb::<i8>(__first, lm1, __last).__out_;
    *__first = tmp;
    fp1
}

#[inline]
pub unsafe fn __rotate_impl__ClassicAlgPolicy_i8_ptr(
    __first: *mut i8,
    __middle: *mut i8,
    __last: *mut i8,
    p4: random_access_iterator_tag,
) -> *mut i8 {
    if _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_e1aa5::<i8>(__first, 1) == __middle {
        return __rotate_left__ClassicAlgPolicy_i8_ptr(__first, __last);
    }
    if _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_e1aa5::<i8>(__middle, 1) == __last {
        return __rotate_right__ClassicAlgPolicy_i8_ptr(__first, __last);
    }
    __Cr___rotate_random_access_T_T_T_91_39adf::<i8>(__first, __middle, __last)
}

#[inline]
pub unsafe fn __rotate__ClassicAlgPolicy_i8_ptr_i8_ptr(
    __first: *mut i8,
    __middle: *mut i8,
    __last: *mut i8,
) -> pair<*mut i8, *mut i8> {
    let last_iter = _IterOps__ClassicAlgPolicy::next::<*mut i8>(__middle, __last);
    if __first == __middle {
        return pair::<*mut i8, *mut i8>::__Cr_new_T_T_155_a811d(last_iter, last_iter);
    }
    if __middle == __last {
        return pair::<*mut i8, *mut i8>::__Cr_new_T_T_155_a811d(__first, last_iter);
    }
    let result =
        __rotate_impl__ClassicAlgPolicy_i8_ptr(__first, __middle, last_iter, rt::zeroed!(random_access_iterator_tag));
    pair::<*mut i8, *mut i8>::__Cr_new_T_T_155_a811d(result, last_iter)
}

#[inline]
pub unsafe fn rotate_i8_ptr(__first: *mut i8, __middle: *mut i8, __last: *mut i8) -> *mut i8 {
    __rotate__ClassicAlgPolicy_i8_ptr_i8_ptr(__first, __middle, __last).first
}
