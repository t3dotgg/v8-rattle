// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/globals.h
// What libv8.so has in another form than src/copies/common/globals.rs, or alone.

use super::*;

pub unsafe fn function_cast(addr: usize) -> Option<unsafe extern "C" fn(usize, usize) -> usize> {
    rt::c_fn_from_address::<Option<unsafe extern "C" fn(usize, usize) -> usize>>(addr)
}
