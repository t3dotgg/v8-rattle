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
use crate::test_::common::copies::lib::__algorithm::move_::__move_4eff;
use crate::test_::common::copies::lib::__algorithm::move_backward::__move_backward_1007;
use crate::test_::common::copies::lib::__algorithm::swap_ranges::__swap_ranges_a39b;
use crate::test_::common::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_TestInfo_ptr_ptr, op_eq___wrap_iter_TestInfo_ptr_ptr_ref,
};
use crate::test_::common::copies::lib::__utility::pair::pair_502c;

#[inline]
pub unsafe fn __rotate_left_b5e3(
    __first: __wrap_iter_TestInfo_ptr_ptr,
    __last: __wrap_iter_TestInfo_ptr_ptr,
) -> __wrap_iter_TestInfo_ptr_ptr {
    let tmp = *_IterOps__ClassicAlgPolicy::__iter_move_08fc(__first);
    let lm1 =
        __move_4eff(_IterOps__ClassicAlgPolicy::next___wrap_iter_TestInfo_ptr_ptr_ref(__first, 1), __last, __first)
            .__out_;
    *lm1.op_deref() = tmp;
    lm1
}

#[inline]
pub unsafe fn __rotate_right_b945(
    __first: __wrap_iter_TestInfo_ptr_ptr,
    __last: __wrap_iter_TestInfo_ptr_ptr,
) -> __wrap_iter_TestInfo_ptr_ptr {
    let lm1 = _IterOps__ClassicAlgPolicy::prev___wrap_iter_TestInfo_ptr_ptr_ref(__last, 1);
    let tmp = *_IterOps__ClassicAlgPolicy::__iter_move_08fc(lm1);
    let fp1 = __move_backward_1007(__first, lm1, __last).__out_;
    *__first.op_deref() = tmp;
    fp1
}

#[inline]
pub unsafe fn __rotate_random_access_d6b5(
    mut __first: __wrap_iter_TestInfo_ptr_ptr,
    __middle: __wrap_iter_TestInfo_ptr_ptr,
    __sent: __wrap_iter_TestInfo_ptr_ptr,
) -> __wrap_iter_TestInfo_ptr_ptr {
    let mut left = _IterOps__ClassicAlgPolicy::distance___wrap_iter_TestInfo_ptr_ptr(__first, __middle);
    let mut right = _IterOps__ClassicAlgPolicy::distance___wrap_iter_TestInfo_ptr_ptr(__middle, __sent);
    let last: __wrap_iter_TestInfo_ptr_ptr = __first.op_add(right);
    let mut min_len: isize = left.min(right);
    while min_len > 0 {
        if left <= right {
            loop {
                __swap_ranges_a39b(__first, __first.op_add(left), __first.op_add(left));
                __wrap_iter_TestInfo_ptr_ptr::op_add_assign(&raw mut __first, left);
                right = right.wrapping_sub(left);
                if left > right {
                    break;
                }
            }
            min_len = right;
        } else {
            loop {
                __swap_ranges_a39b(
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
pub unsafe fn __rotate_impl_dfe9(
    __first: __wrap_iter_TestInfo_ptr_ptr,
    __middle: __wrap_iter_TestInfo_ptr_ptr,
    __last: __wrap_iter_TestInfo_ptr_ptr,
    p4: random_access_iterator_tag,
) -> __wrap_iter_TestInfo_ptr_ptr {
    if op_eq___wrap_iter_TestInfo_ptr_ptr_ref(
        _IterOps__ClassicAlgPolicy::next___wrap_iter_TestInfo_ptr_ptr_ref(__first, 1),
        __middle,
    ) {
        return __rotate_left_b5e3(__first, __last);
    }
    if op_eq___wrap_iter_TestInfo_ptr_ptr_ref(
        _IterOps__ClassicAlgPolicy::next___wrap_iter_TestInfo_ptr_ptr_ref(__middle, 1),
        __last,
    ) {
        return __rotate_right_b945(__first, __last);
    }
    __rotate_random_access_d6b5(__first, __middle, __last)
}

#[inline]
pub unsafe fn __rotate_0aad(
    __first: __wrap_iter_TestInfo_ptr_ptr,
    __middle: __wrap_iter_TestInfo_ptr_ptr,
    __last: __wrap_iter_TestInfo_ptr_ptr,
) -> pair_502c {
    let last_iter = _IterOps__ClassicAlgPolicy::next___wrap_iter_TestInfo_ptr_ptr(__middle, __last);
    if op_eq___wrap_iter_TestInfo_ptr_ptr_ref(__first, __middle) {
        return pair_502c::new_5e7e(last_iter, last_iter);
    }
    if op_eq___wrap_iter_TestInfo_ptr_ptr_ref(__middle, __last) {
        return pair_502c::new_f82d(__first, last_iter);
    }
    let result = __rotate_impl_dfe9(__first, __middle, last_iter, rt::zeroed!(random_access_iterator_tag));
    pair_502c::new_f82d(result, last_iter)
}
