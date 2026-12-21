// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h
// What libv8.so has in another form than src/copies/base/logging.rs, or alone.

use super::*;

#[inline(always)]
pub unsafe fn cmp_ne_impl_fn(
    lhs: Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>,
    rhs: Option<unsafe extern "C" fn(*mut rt::c_void, usize, usize) -> usize>,
) -> bool {
    rt::fn_address(lhs) != rt::fn_address(rhs)
}
