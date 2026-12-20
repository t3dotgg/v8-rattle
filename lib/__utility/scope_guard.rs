// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/scope_guard.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __scope_guard<_Func> {
    pub __func_: _Func,
}

impl<_Func: Copy> __scope_guard<_Func> {
    #[inline]
    pub unsafe fn new(__func: _Func) -> Self { Self { __func_: __func } }
}

#[inline]
pub unsafe fn __make_scope_guard<_Func: Copy>(ret: *mut __scope_guard<_Func>, __func: _Func) {
    *ret = __scope_guard::<_Func>::new(__func);
}
