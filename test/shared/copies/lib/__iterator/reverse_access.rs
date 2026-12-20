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

use crate::test_::shared::copies::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_vector_i32_ptr;
use crate::test_::shared::copies::lib::__vector::vector::vector_vector_i32;

#[inline]
pub unsafe fn rbegin_vector_vector_i32(__c: *mut vector_vector_i32) -> reverse_iterator___wrap_iter_vector_i32_ptr {
    vector_vector_i32::rbegin(__c)
}

#[inline]
pub unsafe fn rend_vector_vector_i32(__c: *mut vector_vector_i32) -> reverse_iterator___wrap_iter_vector_i32_ptr {
    vector_vector_i32::rend(__c)
}
