// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/reverse_iterator.h

use crate::lib::__iterator::wrap_iter::__wrap_iter_string_ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator___wrap_iter_string_ptr {
    pub current: __wrap_iter_string_ptr,
}
