// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/invoke.h

use crate::src::torque::copies::lib::__type_traits::invoke::{__invoke_40a6, __invoke_ab4e};
use crate::src::torque::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKey_b7f8, HashKey_hash_Item_Item_0_8,
};

#[inline]
pub unsafe fn invoke_9d79(__f: *mut HashKey_b7f8, __args: usize) -> usize { __invoke_ab4e(__f, __args) }

#[inline]
pub unsafe fn invoke_67a2(__f: *mut HashKey_hash_Item_Item_0_8, __args: usize) -> usize { __invoke_40a6(__f, __args) }
