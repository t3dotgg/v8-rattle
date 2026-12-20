// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/format_error.h

use crate::imports::__libcpp_verbose_abort_87ddb;

#[inline]
pub unsafe fn __throw_format_error(__s: *const i8) -> ! {
    __libcpp_verbose_abort_87ddb(c"format_error was thrown in -fno-exceptions mode with message \"%s\"".as_ptr(), __s)
}
