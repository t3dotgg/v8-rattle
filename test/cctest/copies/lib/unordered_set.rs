// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/unordered_set

use crate::src::copies::lib::__hash_table::__hash_table_u32_hash_u32_9f31;
use crate::src::copies::lib::__utility::pair::pair_db20;
use crate::src::copies::lib::unordered_set::unordered_set_u32;
use crate::test_::cctest::copies::lib::__hash_table::__hash_table_isize_hash_isize_63fe;
use crate::test_::cctest::copies::lib::__utility::pair::pair_8cbb;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_isize {
    pub __table_: __hash_table_isize_hash_isize_63fe,
}

impl rt::Destroy for unordered_set_isize {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_isize) { unordered_set_isize::dtor(this) }
}

impl rt::Destroy for unordered_set_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_u32) { unordered_set_u32::dtor(this) }
}

impl unordered_set_isize {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_isize_hash_isize_63fe::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_isize_hash_isize_63fe::dtor(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __hash_table_isize_hash_isize_63fe::size_const(&raw const (*this).__table_)
    }

    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut isize) -> pair_8cbb {
        pair_8cbb::new_abda(__hash_table_isize_hash_isize_63fe::__emplace_unique_isize(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_u32 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const u32) -> pair_db20 {
        pair_db20::new_4190(__hash_table_u32_hash_u32_9f31::__emplace_unique_u32_ref(&raw mut (*this).__table_, __x))
    }

    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const u32) -> usize {
        __hash_table_u32_hash_u32_9f31::__count_unique_u32(&raw const (*this).__table_, __k)
    }
}
