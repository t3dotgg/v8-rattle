// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/memory.h
// What libv8.so has in another form than src/base/platform/memory.rs, or alone.

use super::*;
#[cfg(feature = "v8")]
use crate::src::copies::base::logging::cmp_ne_impl_i32_2;

#[inline]
pub unsafe fn realloc(memory: *mut rt::c_void, size: usize) -> *mut rt::c_void {
    // The result of realloc with zero size is implementation dependent.
    // Disallow it.
    let _cmp = cmp_ne_impl_i32_2::<usize>(0, size);
    rt::check!(_cmp, v8_fatal, c"0 != size");
    rt::realloc(memory, size)
}
