// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/size.h

use crate::lib::array::__Cr_array_92459;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::objects::Object;

#[inline]
pub unsafe fn size_array_DirectHandle_Object_0(__c: __Cr_array_92459<DirectHandle<Object>>) -> usize { __c.size() }
