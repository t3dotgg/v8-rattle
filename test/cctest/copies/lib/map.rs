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

use crate::lib::map::{MapUsizeI32, MultimapCodeEntryMapInfo};
use crate::lib::memory::allocator;
use crate::lib::tree::TreeNodeUsizeI32;
use rt::{Place as _, Ptr, Text as _};

impl rt::Destroy for MapUsizeI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapUsizeI32) { MapUsizeI32::destroy_3::<allocator<TreeNodeUsizeI32>>(&*this) }
}

impl MultimapCodeEntryMapInfo {
    #[inline]
    pub unsafe fn size(&self) -> usize { self.__tree.size() }
}
