// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/memory.cc, src/heap/cppgc-internal/memory.h

use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn check_memory_is_inaccessible_is_noop() -> bool { true }

#[inline(always)]
pub unsafe fn set_memory_inaccessible(address: Ptr<rt::c_void>, size: usize) { rt::memset(address, 0i32, size); }

#[inline(never)]
#[cfg_attr(sanitizer, sanitize(address = "off"))]
pub unsafe fn no_sanitize_memset(address: Ptr<rt::c_void>, c: i8, bytes: usize) {
    let base = address.cast::<u8>();
    for i in 0..bytes {
        rt::store_volatile(base.add(i), c as u8);
    }
}
