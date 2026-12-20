//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__new/launder.h

use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::profiling::internal::sample_recorder::HashtablezSampler;

#[inline]
pub unsafe fn launder_HashtablezSampler(__p: *mut HashtablezSampler) -> *mut HashtablezSampler { __p }

#[inline]
pub unsafe fn launder_const_string(__p: *const string) -> *const string { __p }
