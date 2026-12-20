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

use crate::lib::__iterator::wrap_iter::__wrap_iter;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __fn {
    pub _empty: u8,
}

impl __fn {
    #[inline]
    pub unsafe fn __iter_move_call_T_const_73_eb93f<T: Copy>(self, __i: *mut T) -> *mut T { __i }

    #[inline]
    pub unsafe fn __iter_move_call_T_const_73_bc165<T: Copy>(self, __i: __wrap_iter<*mut T>) -> *mut T {
        __i.op_deref()
    }
}

pub const iter_move: __fn = __fn { _empty: 0 };
