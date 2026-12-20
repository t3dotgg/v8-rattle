// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/map
// What libv8.so has in another form than lib/map.rs, or alone.

use super::*;

impl MultimapTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TreeTask::destroy_task(&raw mut (*this).__tree); }
}
