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

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::src::copies::lib::__split_buffer::__split_buffer_pointer_layout_24ef;
use crate::src::copies::lib::deque::deque_HeapGraphEdge;
use crate::src::profiler::heap_snapshot_generator::HeapGraphEdge;

impl deque_HeapGraphEdge {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __i: usize) -> *mut HeapGraphEdge {
        rt::check!(
            __i < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1539: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        let p: usize = (*this).__start_.wrapping_add(__i);
        (*__split_buffer_pointer_layout_24ef::begin(&raw mut (*this).__map_.base).add(p / 21)).add(p % 21)
    }
}
