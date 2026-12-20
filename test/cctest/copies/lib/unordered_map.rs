// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/unordered_map

use crate::test_::cctest::copies::lib::__hash_table::__hash_table_71fe;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_string_d1f4 {
    pub _empty: u8,
}

impl __unordered_map_hasher_string_d1f4 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_string_7a50 {
    pub _empty: u8,
}

impl __unordered_map_equal_string_7a50 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_string_CcTest_ptr {
    pub __table_: __hash_table_71fe,
}

impl unordered_map_string_CcTest_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_71fe::new() } }
}
