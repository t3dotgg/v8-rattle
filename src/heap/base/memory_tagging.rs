// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/memory-tagging.cc, src/heap/base/memory-tagging.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

// Helper functions for Arm's Memory Tagging Extension (MTE).

/// SuspendTagCheckingScope stops checking MTE tags whilst it's alive. This is
/// useful for traversing the stack during garbage collection.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuspendTagCheckingScope {
    pub _empty: u8,
}

impl rt::Destroy for SuspendTagCheckingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SuspendTagCheckingScope) { SuspendTagCheckingScope::destroy(&*this) }
}

impl SuspendTagCheckingScope {
    /// MTE only works on AArch64 Android and Linux.
    pub unsafe fn construct(&self) {}

    pub unsafe fn destroy(&self) {}
}
