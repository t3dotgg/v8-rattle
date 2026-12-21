// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/reverse_access.h

use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::reverse_iterator;
use crate::src::codegen::x64::register_x64::Register;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn rbegin(__il: initializer_list<Register>) -> reverse_iterator<Ptr<Register>> {
    reverse_iterator::new(__il.end())
}

#[inline]
pub unsafe fn rend(__il: initializer_list<Register>) -> reverse_iterator<Ptr<Register>> {
    reverse_iterator::new(__il.begin())
}
