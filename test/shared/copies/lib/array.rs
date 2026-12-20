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

use crate::lib::array::__Cr_array_8103f;
use crate::src::codegen::machine_type::MachineType;

impl __Cr_array_8103f<MachineType, 2> {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut MachineType { std::ptr::null_mut::<MachineType>() }
}
