//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/fence.h

use crate::lib::__atomic::memory_order::memory_order;
use crate::lib::__atomic::support::c11::{__cxx_atomic_signal_fence, __cxx_atomic_thread_fence};

#[inline]
pub unsafe fn atomic_thread_fence(__m: memory_order) { __cxx_atomic_thread_fence(__m); }

#[inline]
pub unsafe fn atomic_signal_fence(__m: memory_order) { __cxx_atomic_signal_fence(__m); }
