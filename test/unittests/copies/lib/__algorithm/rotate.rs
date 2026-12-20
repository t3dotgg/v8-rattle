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
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_pair_usize_i32_ptr, op_eq___wrap_iter_pair_usize_i32_ptr_ref,
};
use crate::test_::unittests::copies::lib::__utility::pair::pair_644b;

#[inline]
pub unsafe fn __rotate_forward_f900(
    mut __first: __wrap_iter_pair_usize_i32_ptr,
    mut __middle: __wrap_iter_pair_usize_i32_ptr,
    __last: __wrap_iter_pair_usize_i32_ptr,
) -> __wrap_iter_pair_usize_i32_ptr {
    let mut i = __middle;
    loop {
        _IterOps__ClassicAlgPolicy::iter_swap_6311(__first, i);
        __wrap_iter_pair_usize_i32_ptr::op_inc(&raw mut __first);
        let p_1 = __wrap_iter_pair_usize_i32_ptr::op_inc(&raw mut i) as *const __wrap_iter_pair_usize_i32_ptr;
        if op_eq___wrap_iter_pair_usize_i32_ptr_ref(*p_1, __last) {
            break;
        }
        if op_eq___wrap_iter_pair_usize_i32_ptr_ref(__first, __middle) {
            __middle = i;
        }
    }
    let r = __first;
    if !op_eq___wrap_iter_pair_usize_i32_ptr_ref(__first, __middle) {
        i = __middle;
        loop {
            _IterOps__ClassicAlgPolicy::iter_swap_6311(__first, i);
            __wrap_iter_pair_usize_i32_ptr::op_inc(&raw mut __first);
            let p_3 = __wrap_iter_pair_usize_i32_ptr::op_inc(&raw mut i) as *const __wrap_iter_pair_usize_i32_ptr;
            if op_eq___wrap_iter_pair_usize_i32_ptr_ref(*p_3, __last) {
                if op_eq___wrap_iter_pair_usize_i32_ptr_ref(__first, __middle) {
                    break;
                }
                i = __middle;
            } else if op_eq___wrap_iter_pair_usize_i32_ptr_ref(__first, __middle) {
                __middle = i;
            }
        }
    }
    r
}

#[inline]
pub unsafe fn __rotate_impl_cdc4(
    __first: __wrap_iter_pair_usize_i32_ptr,
    __middle: __wrap_iter_pair_usize_i32_ptr,
    __last: __wrap_iter_pair_usize_i32_ptr,
    p4: random_access_iterator_tag,
) -> __wrap_iter_pair_usize_i32_ptr {
    __rotate_forward_f900(__first, __middle, __last)
}

#[inline]
pub unsafe fn __rotate_eea2(
    __first: __wrap_iter_pair_usize_i32_ptr,
    __middle: __wrap_iter_pair_usize_i32_ptr,
    __last: __wrap_iter_pair_usize_i32_ptr,
) -> pair_644b {
    let last_iter = _IterOps__ClassicAlgPolicy::next___wrap_iter_pair_usize_i32_ptr(__middle, __last);
    if op_eq___wrap_iter_pair_usize_i32_ptr_ref(__first, __middle) {
        return pair_644b::new_600d(last_iter, last_iter);
    }
    if op_eq___wrap_iter_pair_usize_i32_ptr_ref(__middle, __last) {
        return pair_644b::new_1702(__first, last_iter);
    }
    let result = __rotate_impl_cdc4(__first, __middle, last_iter, rt::zeroed!(random_access_iterator_tag));
    pair_644b::new_1702(result, last_iter)
}
