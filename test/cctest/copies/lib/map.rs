// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/map

use crate::lib::map::MapUsizeI32;
use crate::lib::memory::allocator;
use crate::lib::tree::TreeNodeUsizeI32;

impl rt::Destroy for MapUsizeI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapUsizeI32) { MapUsizeI32::destroy_2::<allocator<TreeNodeUsizeI32>>(this) }
}
