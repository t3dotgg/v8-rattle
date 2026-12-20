// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/data.h

use crate::src::handles::handles::DirectHandle_Object;
use crate::test_::shared::copies::lib::array::array_DirectHandle_Object_0;

#[inline]
pub unsafe fn data_array_DirectHandle_Object_0(__c: *mut array_DirectHandle_Object_0) -> *mut DirectHandle_Object {
    array_DirectHandle_Object_0::data(__c)
}
