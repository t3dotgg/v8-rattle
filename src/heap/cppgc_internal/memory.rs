// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/memory.cc, src/heap/cppgc-internal/memory.h

#[inline(never)]
pub unsafe fn NoSanitizeMemset(address: *mut rt::c_void, c: i8, bytes: usize) {
    let base = address as *mut u8;
    for i in 0..bytes {
        rt::store_volatile(base.add(i), c as u8);
    }
}

#[inline]
pub unsafe fn CheckMemoryIsInaccessibleIsNoop() -> bool { true }

#[inline(always)]
pub unsafe fn SetMemoryInaccessible(address: *mut rt::c_void, size: usize) { rt::memset(address, 0i32, size); }
