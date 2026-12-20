//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/swap.h

use crate::src::torque::copies::lib::__vector::vector::vector_Item;

#[inline]
pub unsafe fn swap_Item_allocator_Item(__x: *mut vector_Item, __y: *mut vector_Item) { vector_Item::swap(__x, __y); }
