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

use crate::lib::__hash_table::__hash_table_71fe;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_string_CcTest_ptr {
    pub __table_: __hash_table_71fe,
}

impl unordered_map_string_CcTest_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_71fe::__Cr_new_a63f9() } }
}
