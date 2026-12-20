// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/sandbox-malloc.h
// What libv8.so has in another form than src/sandbox/sandbox_malloc.rs, or alone.

use super::*;
use crate::include::v8_platform::AllocatorVtable;

pub unsafe fn sandbox_alloc_array(num_elements: usize) -> *mut u8 {
    // It is generally unsafe to allocate non-trivial objects inside the sandbox,
    // in particular anything containing pointers. The static_assert is a
    // best-effort attempt to catch such cases, but it doesn't work for all
    // unsafe cases, for example raw pointer fields or Address values.
    // TODO(427464384): this is a little too strict, e.g. for std::atomic.
    let size = check_mul(num_elements, size_of::<u8>())
        .value_or_die::<{ IntegerRepresentation::Unsigned as i32 }>()
        .to_usize();
    let allocator = IsolateGroup::get_in_sandbox_allocator(IsolateGroup::current());
    let raw_memory: *mut rt::c_void =
        ((**(allocator as *const *const AllocatorVtable)).allocate_uninitialized)(allocator, size);
    if raw_memory.is_null() {
        V8::fatal_process_out_of_memory(
            std::ptr::null_mut::<Isolate>(),
            c"SandboxAllocArray".as_ptr(),
            NO_OOM_DETAILS.p(),
        );
    }
    rt::memset(raw_memory, 0i32, size);
    raw_memory as *mut u8
}

#[inline]
pub unsafe fn sandbox_free(ptr: *mut rt::c_void) {
    let allocator = IsolateGroup::get_in_sandbox_allocator(IsolateGroup::current());
    ((**(allocator as *const *const AllocatorVtable)).free)(allocator, ptr);
}
