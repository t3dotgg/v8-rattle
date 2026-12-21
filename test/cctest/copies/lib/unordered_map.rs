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

use crate::lib::hash_table::HashTableCcTest;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedMapCcTest {
    pub __table: HashTableCcTest,
}

impl UnorderedMapCcTest {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table: HashTableCcTest::new() } }
}
