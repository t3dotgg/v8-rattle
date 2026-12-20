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

use crate::src::copies::lib::__split_buffer::__split_buffer_1a8e;
use crate::src::copies::lib::deque::deque_0f0e;

impl deque_0f0e {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_1a8e::new(), __start_: 0, __size_: 0 } }
}
