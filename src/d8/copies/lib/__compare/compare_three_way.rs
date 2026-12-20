// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__compare/compare_three_way.h

use crate::lib::__compare::compare_three_way::compare_three_way;
use crate::lib::__compare::ordering::strong_ordering;
use crate::src::d8::d8::Worker;

impl compare_three_way {
    #[inline]
    pub unsafe fn call_Worker_ptr_Worker_ptr(self, __t: *mut Worker, __u: *mut Worker) -> strong_ordering {
        if __t < __u {
            strong_ordering::less
        } else if __t > __u {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        }
    }
}
