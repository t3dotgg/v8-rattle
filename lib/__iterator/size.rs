// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/size.h

use crate::lib::third_party::abseil_cpp::absl::base::internal::spinlock_wait::SpinLockWaitTransition;

#[inline]
pub unsafe fn size_SpinLockWaitTransition_3(p1: *const [SpinLockWaitTransition; 3]) -> usize { 3 }
