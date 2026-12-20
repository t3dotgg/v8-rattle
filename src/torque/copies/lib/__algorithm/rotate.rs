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
use crate::lib::__algorithm::swap_ranges::__Cr___swap_ranges_T_T_T_50_41027;
use crate::lib::__iterator::iterator_traits::random_access_iterator_tag;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__utility::pair::pair_f4d0;
use crate::src::torque::copies::lib::__algorithm::move_::__move_d43c;
use crate::src::torque::copies::lib::__algorithm::move_backward::__move_backward_9580;
use crate::src::torque::declarable::ExternMacro;

#[inline]
pub unsafe fn __rotate_left_09c4(
    __first: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
) -> __wrap_iter<*mut *const ExternMacro> {
    let tmp = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*const ExternMacro>(__first);
    let lm1 = __move_d43c(
        _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_f965f::<*const ExternMacro>(__first, 1),
        __last,
        __first,
    )
    .__out_;
    *lm1.op_deref() = tmp;
    lm1
}

#[inline]
pub unsafe fn __rotate_right_efc5(
    __first: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
) -> __wrap_iter<*mut *const ExternMacro> {
    let lm1: __wrap_iter<*mut *const ExternMacro> =
        _IterOps__ClassicAlgPolicy::__Cr_prev_T_isize_156_a856b::<*const ExternMacro>(__last, 1);
    let tmp = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*const ExternMacro>(lm1);
    let fp1 = __move_backward_9580(__first, lm1, __last).__out_;
    *__first.op_deref() = tmp;
    fp1
}

#[inline]
pub unsafe fn __rotate_random_access_fd6c(
    mut __first: __wrap_iter<*mut *const ExternMacro>,
    __middle: __wrap_iter<*mut *const ExternMacro>,
    __sent: __wrap_iter<*mut *const ExternMacro>,
) -> __wrap_iter<*mut *const ExternMacro> {
    let mut left: isize =
        _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<*const ExternMacro>(__first, __middle);
    let mut right: isize =
        _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<*const ExternMacro>(__middle, __sent);
    let last: __wrap_iter<*mut *const ExternMacro> = __first.__Cr_op_add_isize_const_972f5(right);
    let mut min_len = left.min(right);
    while min_len > 0 {
        if left <= right {
            loop {
                __Cr___swap_ranges_T_T_T_50_41027::<*const ExternMacro>(
                    __first,
                    __first.__Cr_op_add_isize_const_972f5(left),
                    __first.__Cr_op_add_isize_const_972f5(left),
                );
                __wrap_iter::<*mut *const ExternMacro>::__Cr_op_add_assign_isize_e160d(&raw mut __first, left);
                right = right.wrapping_sub(left);
                if left > right {
                    break;
                }
            }
            min_len = right;
        } else {
            loop {
                __Cr___swap_ranges_T_T_T_50_41027::<*const ExternMacro>(
                    __first.__Cr_op_add_isize_const_972f5(left.wrapping_sub(right)),
                    __first.__Cr_op_add_isize_const_972f5(left),
                    __first.__Cr_op_add_isize_const_972f5(left),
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
pub unsafe fn __rotate_impl_000c(
    __first: __wrap_iter<*mut *const ExternMacro>,
    __middle: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
    p4: random_access_iterator_tag,
) -> __wrap_iter<*mut *const ExternMacro> {
    if __Cr_op_eq_T_T_bc68b::<*const ExternMacro>(
        _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_f965f::<*const ExternMacro>(__first, 1),
        __middle,
    ) {
        return __rotate_left_09c4(__first, __last);
    }
    if __Cr_op_eq_T_T_bc68b::<*const ExternMacro>(
        _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_f965f::<*const ExternMacro>(__middle, 1),
        __last,
    ) {
        return __rotate_right_efc5(__first, __last);
    }
    __rotate_random_access_fd6c(__first, __middle, __last)
}

#[inline]
pub unsafe fn __rotate_315f(
    __first: __wrap_iter<*mut *const ExternMacro>,
    __middle: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
) -> pair_f4d0 {
    let last_iter: __wrap_iter<*mut *const ExternMacro> =
        _IterOps__ClassicAlgPolicy::next::<__wrap_iter<*mut *const ExternMacro>>(__middle, __last);
    if __Cr_op_eq_T_T_bc68b::<*const ExternMacro>(__first, __middle) {
        return pair_f4d0::__Cr_new_T_T_155_a811d(last_iter, last_iter);
    }
    if __Cr_op_eq_T_T_bc68b::<*const ExternMacro>(__middle, __last) {
        return pair_f4d0::__Cr_new_T_T_155_a811d(__first, last_iter);
    }
    let result: __wrap_iter<*mut *const ExternMacro> =
        __rotate_impl_000c(__first, __middle, last_iter, rt::zeroed!(random_access_iterator_tag));
    pair_f4d0::__Cr_new_T_T_155_a811d(result, last_iter)
}
