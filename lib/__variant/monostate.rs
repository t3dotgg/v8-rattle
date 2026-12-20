// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__variant/monostate.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct monostate {
    pub _empty: u8,
}

#[inline]
pub unsafe fn op_eq(p1: monostate, p2: monostate) -> bool { true }
