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

use crate::test_::common::copies::lib::streambuf::streambuf_sputbackc_Lambda;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __scope_guard_Lambda {
    pub __func_: streambuf_sputbackc_Lambda,
}

impl __scope_guard_Lambda {
    #[inline]
    pub unsafe fn new(__func: streambuf_sputbackc_Lambda) -> Self { Self { __func_: __func } }
}

#[inline]
pub unsafe fn __make_scope_guard_Lambda(ret: *mut __scope_guard_Lambda, __func: streambuf_sputbackc_Lambda) {
    *ret = __scope_guard_Lambda::new(__func);
}
