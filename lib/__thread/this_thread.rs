// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__thread/this_thread.h

use crate::lib::__thread::support::pthread::__libcpp_thread_yield;

#[inline]
pub unsafe fn yield_() { __libcpp_thread_yield(); }
