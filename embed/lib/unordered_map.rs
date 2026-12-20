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
// What libv8.so has in another form than lib/unordered_map.rs, or alone.

use super::*;

impl<_Key: Copy, _Tp: Copy, _Hash: Copy, _Pred: Copy> unordered_map<_Key, _Tp, _Hash, _Pred> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        __hash_table::destroy_3(&raw mut (*this).__table);
    }
}
