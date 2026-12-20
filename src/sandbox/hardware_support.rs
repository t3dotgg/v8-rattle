// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/hardware-support.h

use crate::src::common::code_memory_access::New_2;

/// Scope object to document and enforce that code does not access in-sandbox
/// data. This provides a certain level of guarantees that code cannot be
/// influenced by (possibly) attacker-controlled data inside the sandbox.
/// In DEBUG builds with sandbox hardware support enabled, this property is
/// enforced at runtime by removing read and write access to the sandbox address
/// space. The only exception are read-only pages, which will still be readable.
///
/// These scopes can be arbitrarily nested and can be allocated both on the
/// stack and on the heap. Sandbox access will be disallowed as long as at least
/// one scope remains active.
/// However, these scopes must retain a strict LIFO ordering, with an inner
/// scope always being destroyed before any of its surrounding scopes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowSandboxAccess {
    pub _empty: u8,
}

impl DisallowSandboxAccess {
    #[inline]
    pub unsafe fn new(reason: *const i8) -> Self { Self { _empty: 0 } }
}

impl New_2 for DisallowSandboxAccess {
    #[inline(always)]
    unsafe fn new(reason: *const i8) -> Self { DisallowSandboxAccess::new(reason) }
}

/// Convenience function to test whether we can use signal handlers from
/// sandboxed code. See https://crbug.com/429173713 for more details.
#[inline]
pub unsafe fn hardware_sandboxing_disabled_or_supports_signal_delivery_in_sandbox() -> bool { true }
