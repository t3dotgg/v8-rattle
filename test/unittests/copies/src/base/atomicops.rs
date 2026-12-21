// Copyright 2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/atomicops.h

use rt::{Place as _, Ptr, Text as _};

#[inline(always)]
pub unsafe fn release_compare_and_swap(ptr: *mut i8, old_value: i8, new_value: i8) -> i8 {
    rt::atomic_compare_and_swap(ptr, old_value, new_value, rt::RELEASE, rt::RELAXED)
}
