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

use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;

#[inline]
pub unsafe fn data_vector_string(__c: *mut vector_string) -> *mut string { vector_string::data(__c) }
