// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/sandbox-malloc.h

use crate::include::v8_platform::Allocator_vtable;
use crate::src::base::numerics::checked_math::CheckMul_usize_usize;
use crate::src::execution::isolate::Isolate;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::init::v8::{V8, V8_kNoOOMDetails};

// General-purpose memory allocator for in-sandbox memory.
//
// If the sandbox is not enabled, this will simply use base::Malloc.
//
// NOTE: This currently uses V8's own array buffer allocator (which is mainly
// used by d8). However, that is a fairly inefficient allocator. In the future
// it would be nice to have a "real" allocator for this purpose instead.
//
// NOTE: this allocator must only be used for UNTRUSTED memory as an attacker
// can corrupt the contents of the returned buffers arbitrarily. As such, it is
// for example generally unsafe to store any pointers in the returned memory.

pub unsafe fn SandboxAllocArray_u8(num_elements: usize) -> *mut u8 {
    // It is generally unsafe to allocate non-trivial objects inside the sandbox,
    // in particular anything containing pointers. The static_assert is a
    // best-effort attempt to catch such cases, but it doesn't work for all
    // unsafe cases, for example raw pointer fields or Address values.
    // TODO(427464384): this is a little too strict, e.g. for std::atomic.
    let size = CheckMul_usize_usize(num_elements, size_of::<u8>()).ValueOrDie_usize_CheckOnFailure().to_usize_usize();
    let allocator = IsolateGroup::GetInSandboxAllocator(IsolateGroup::current());
    let raw_memory: *mut rt::c_void =
        ((**(allocator as *const *const Allocator_vtable)).AllocateUninitialized)(allocator, size);
    if raw_memory.is_null() {
        V8::FatalProcessOutOfMemory(
            std::ptr::null_mut::<Isolate>(),
            c"SandboxAllocArray".as_ptr(),
            V8_kNoOOMDetails.p(),
        );
    }
    rt::memset(raw_memory, 0i32, size);
    raw_memory as *mut u8
}

#[inline]
pub unsafe fn SandboxFree(ptr: *mut rt::c_void) {
    let allocator = IsolateGroup::GetInSandboxAllocator(IsolateGroup::current());
    ((**(allocator as *const *const Allocator_vtable)).Free)(allocator, ptr);
}

/// Deleter struct for use with std::unique_ptr:
///
/// std::unique_ptr<int, SandboxFreeDeleter> foo_ptr(
///     static_cast<int*>(SandboxAlloc(sizeof(int))));
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxFreeDeleter {
    pub _empty: u8,
}

impl SandboxFreeDeleter {
    #[inline]
    pub unsafe fn call(self, p: *mut rt::c_void) { SandboxFree(p); }
}
