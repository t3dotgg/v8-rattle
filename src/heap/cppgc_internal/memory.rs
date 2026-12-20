// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/memory.cc, src/heap/cppgc-internal/memory.h

#[inline]
pub unsafe fn check_memory_is_inaccessible_is_noop() -> bool { true }

#[inline(always)]
pub unsafe fn set_memory_inaccessible(address: *mut rt::c_void, size: usize) { rt::memset(address, 0i32, size); }

#[inline(never)]
pub unsafe fn no_sanitize_memset(address: *mut rt::c_void, c: i8, bytes: usize) {
    let base = address as *mut u8;
    for i in 0..bytes {
        rt::store_volatile(base.add(i), c as u8);
    }
}
