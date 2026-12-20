// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/iter_move.h

use crate::lib::__iterator::iter_move::__fn;
use crate::lib::string::string;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSuite;

impl __fn {
    #[inline]
    pub unsafe fn __iter_move_call_string_ptr_ref_string_ptr_ref_const_73_47c94(self, __i: *mut string) -> *mut string {
        __i
    }

    #[inline]
    pub unsafe fn call_TestSuite_ptr_ptr_ref(self, __i: *mut *mut TestSuite) -> *mut *mut TestSuite { __i }
}
