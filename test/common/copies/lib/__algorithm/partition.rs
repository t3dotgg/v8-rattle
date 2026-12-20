//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/partition.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__iterator::iterator_traits::{bidirectional_iterator_tag, random_access_iterator_tag};
use crate::lib::__iterator::wrap_iter::__wrap_iter_string_ptr;
use crate::lib::string::string;
use crate::src::copies::lib::__iterator::wrap_iter::op_eq___wrap_iter_string_ptr_ref;
use crate::test_::common::copies::lib::__utility::pair::{make_pair_b8c3, pair_a803};

#[inline]
pub unsafe fn __partition_impl_fn_ref_50c9(
    mut __first: __wrap_iter_string_ptr,
    __sentinel: __wrap_iter_string_ptr,
    __pred: *mut Option<unsafe fn(*const string) -> bool>,
    p4: bidirectional_iterator_tag,
) -> pair_a803 {
    let original_last = _IterOps__ClassicAlgPolicy::next___wrap_iter_string_ptr(__first, __sentinel);
    let mut last = original_last;
    loop {
        loop {
            if op_eq___wrap_iter_string_ptr_ref(__first, last) {
                return make_pair_b8c3(__first, original_last);
            }
            if !rt::known(*__pred)(__first.__Cr_op_deref_const_52dff()) {
                break;
            }
            __wrap_iter_string_ptr::__Cr_op_inc_949d8(&raw mut __first);
        }
        loop {
            let p_2 = __wrap_iter_string_ptr::__Cr_op_dec_9a447(&raw mut last) as *const __wrap_iter_string_ptr;
            if op_eq___wrap_iter_string_ptr_ref(__first, *p_2) {
                return make_pair_b8c3(__first, original_last);
            }
            if rt::known(*__pred)(last.__Cr_op_deref_const_52dff()) {
                break;
            }
        }
        _IterOps__ClassicAlgPolicy::iter_swap_b369(__first, last);
        __wrap_iter_string_ptr::__Cr_op_inc_949d8(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __partition_faae(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    __pred: *mut Option<unsafe fn(*const string) -> bool>,
    __iter_category: random_access_iterator_tag,
) -> pair_a803 {
    __partition_impl_fn_ref_50c9(
        __first,
        __last,
        __pred,
        *(&raw const __iter_category as *const bidirectional_iterator_tag),
    )
}

#[inline]
pub unsafe fn partition___wrap_iter_string_ptr_fn(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    mut __pred: Option<unsafe fn(*const string) -> bool>,
) -> __wrap_iter_string_ptr {
    let result = __partition_faae(__first, __last, &raw mut __pred, rt::zeroed!(random_access_iterator_tag));
    result.first
}
