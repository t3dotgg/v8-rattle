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
// What libv8.so has in another form than lib/unordered_set.rs, or alone.

use super::*;
use crate::lib::memory::DestroyAt;

impl<_Value: Copy, _Hash: Copy>
    unordered_set<_Value, _Hash, equal_to<_Value>, allocator<_Value>, __hash_table<_Value, _Hash, equal_to<_Value>>>
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        *mut _Value: DestroyAt<(), 0>,
    {
        <__hash_table<_Value, _Hash, equal_to<_Value>>>::destroy_3(&raw mut (*this).__table);
    }

    #[inline]
    pub unsafe fn destroy_4(this: *mut Self)
    where
        *mut _Value: DestroyAt<(), 0>,
    {
        <__hash_table<_Value, _Hash, equal_to<_Value>>>::destroy_2(&raw mut (*this).__table);
    }
}
