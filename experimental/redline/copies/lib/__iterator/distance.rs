// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/distance.h

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::deque::{__Cr_op_sub_T_T_f510f, __deque_iterator_string_8526};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy_string_view;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_const_iterator_ref_const_iterator_ref_2711f,
    raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
};

#[inline]
pub unsafe fn __distance_d187(__first: __deque_iterator_string_8526, __last: __deque_iterator_string_8526) -> isize {
    __Cr_op_sub_T_T_f510f::<basic_string<i8>, 21>(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_iterator_const_iterator(
    mut __first: raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
    __last: raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
) -> isize {
    let mut r: isize = 0;
    while container_internal_op_ne_const_iterator_ref_const_iterator_ref_2711f::<
        FlatHashSetPolicy_string_view,
        basic_string_view<i8, char_traits_i8>,
    >(&raw const __first, &raw const __last)
    {
        r = r.wrapping_add(1);
        raw_hash_set_FlatHashSetPolicy_string_view_const_iterator::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn distance_const_iterator(
    __first: raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
    __last: raw_hash_set_FlatHashSetPolicy_string_view_const_iterator,
) -> isize {
    __distance_const_iterator_const_iterator(__first, __last)
}

#[inline]
pub unsafe fn distance_af76(__first: __deque_iterator_string_8526, __last: __deque_iterator_string_8526) -> isize {
    __distance_d187(__first, __last)
}
