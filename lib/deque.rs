// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/deque

use crate::lib::__split_buffer::__split_buffer_string_ptr_3201;
use crate::lib::string::string;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_string_8526 {
    pub __m_iter_: *const *mut string,
    pub __ptr_: *mut string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_string {
    pub __map_: __split_buffer_string_ptr_3201,
    pub __start_: usize,
    pub __size_: usize,
}
