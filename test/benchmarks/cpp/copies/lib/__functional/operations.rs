// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/operations.h

use crate::lib::__functional::operations::less;
use crate::test_::benchmarks::cpp::bindings::WrapperTypeInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_WrapperTypeInfo_ptr {
    pub _empty: u8,
}

impl less {
    #[inline]
    pub unsafe fn call_a4e8(self, __t: *mut WrapperTypeInfo, __u: *mut WrapperTypeInfo) -> bool { __t < __u }
}
