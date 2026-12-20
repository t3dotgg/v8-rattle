// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/sandbox-malloc.h

use crate::src::base::numerics::checked_math::check_mul;
use crate::src::base::numerics::safe_conversions_impl::IntegerRepresentation;
use crate::src::execution::isolate::Isolate;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::Allocator;

// General-purpose memory allocator for in-sandbox memory.
//
// If the sandbox is not enabled, this will simply use base::malloc.
//
// NOTE: This currently uses V8's own array buffer allocator (which is mainly
// used by d8). However, that is a fairly inefficient allocator. In the future
// it would be nice to have a "real" allocator for this purpose instead.
//
// NOTE: this allocator must only be used for UNTRUSTED memory as an attacker
// can corrupt the contents of the returned buffers arbitrarily. As such, it is
// for example generally unsafe to store any pointers in the returned memory.

#[cfg(not(feature = "libv8.so"))]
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
    let raw_memory = Allocator::allocate_uninitialized(allocator, size);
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

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn sandbox_free(ptr: *mut rt::c_void) {
    let allocator = IsolateGroup::get_in_sandbox_allocator(IsolateGroup::current());
    Allocator::free(allocator, ptr);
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
    pub unsafe fn call(self, p: *mut rt::c_void) { sandbox_free(p); }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/sandbox/sandbox_malloc.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
