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

use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::initializer_list::initializer_list;
use crate::src::codegen::x64::register_x64::Register;

#[inline]
pub unsafe fn rbegin_Register(__il: initializer_list<Register>) -> reverse_iterator<*const Register> {
    reverse_iterator::<*const Register>::new(__il.end())
}

#[inline]
pub unsafe fn rend_Register(__il: initializer_list<Register>) -> reverse_iterator<*const Register> {
    reverse_iterator::<*const Register>::new(__il.begin())
}
