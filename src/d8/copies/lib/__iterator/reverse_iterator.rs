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

use crate::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_string_ptr;
use crate::lib::__iterator::wrap_iter::__wrap_iter_string_ptr;
use crate::lib::string::string;

impl reverse_iterator___wrap_iter_string_ptr {
    #[inline]
    pub unsafe fn __Cr_new___wrap_iter_string_ptr_29abe(__x: __wrap_iter_string_ptr) -> Self { Self { current: __x } }

    #[inline]
    pub unsafe fn __Cr_op_deref_const_92017(self) -> *mut string {
        let mut tmp = self.current;
        (*__wrap_iter_string_ptr::__Cr_op_dec_9a447(&raw mut tmp)).__Cr_op_deref_const_52dff()
    }
}
