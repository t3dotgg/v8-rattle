// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/next.h

use crate::lib::__tree::__tree_const_iterator_bc52;
use crate::lib::__utility::pair::pair_const_u32_SmallVector_u8_8;
use crate::lib::deque::__deque_iterator_fe89;
use crate::lib::map::__map_const_iterator;
use crate::src::copies::lib::__iterator::advance::{
    advance_4644, advance_714b, advance_ca51, advance_iterator_isize_isize_0,
};
use crate::third_party::abseil_cpp::absl::container::internal::btree::{btree_iterator, btree_node_c0b6};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_FlatHashSetPolicy_i32_iterator;

#[inline]
pub unsafe fn next_cc47(
    mut __x: btree_iterator<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>,
    __n: isize,
) -> btree_iterator<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6> {
    advance_4644(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_iterator_0(
    mut __x: raw_hash_set_FlatHashSetPolicy_i32_iterator,
    __n: isize,
) -> raw_hash_set_FlatHashSetPolicy_i32_iterator {
    advance_iterator_isize_isize_0(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_0973(mut __x: __deque_iterator_fe89, __n: isize) -> __deque_iterator_fe89 {
    advance_ca51(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_8b09(
    mut __x: __map_const_iterator<__tree_const_iterator_bc52>,
    __n: isize,
) -> __map_const_iterator<__tree_const_iterator_bc52> {
    advance_714b(&raw mut __x, __n);
    __x
}
