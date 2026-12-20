// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/iter_swap.h

use crate::lib::__concepts::swappable::swap;
use crate::src::compiler::bytecode_analysis::LoopInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __fn {
    pub _empty: u8,
}

impl __fn {
    #[inline]
    pub unsafe fn call_i32_ptr_ref_i32_ptr_ref(self, __x: *mut i32, __y: *mut i32) { swap.call_i32(__x, __y); }

    #[inline]
    pub unsafe fn call_i32_ptr_ref_i32_ptr(self, __x: *mut i32, __y: *mut i32) { swap.call_i32(__x, __y); }

    #[inline]
    pub unsafe fn call_i32_ptr_i32_ptr(self, __x: *mut i32, __y: *mut i32) { swap.call_i32(__x, __y); }

    #[inline]
    pub unsafe fn call_LoopInfo_ptr_ref_26da(self, __x: *mut LoopInfo, __y: *mut LoopInfo) {
        swap.call_LoopInfo(__x, __y);
    }

    #[inline]
    pub unsafe fn call_LoopInfo_ptr_ref_LoopInfo_ptr(self, __x: *mut LoopInfo, __y: *mut LoopInfo) {
        swap.call_LoopInfo(__x, __y);
    }
}

pub const iter_swap: __fn = __fn { _empty: 0 };
