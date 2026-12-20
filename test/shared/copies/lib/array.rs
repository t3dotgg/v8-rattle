// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/array

use crate::lib::array::array_0;
use crate::src::codegen::machine_type::MachineType;

impl array_0<MachineType, 2> {
    #[inline]
    pub unsafe fn data_mut(this: *mut Self) -> *mut MachineType { std::ptr::null_mut::<MachineType>() }
}
