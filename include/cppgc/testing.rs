// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/testing.h

use crate::include::cppgc::heap_handle::HeapHandle;
use rt::{Place as _, Ptr, Text as _};

// Namespace contains testing helpers.

/// Overrides the state of the stack with the provided value. Parameters passed
/// to explicit garbage collection calls still take precedence. Must not be
/// nested.
///
/// This scope is useful to make the garbage collector consider the stack when
/// tasks that invoke garbage collection (through the provided platform) contain
/// interesting pointers on its stack.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OverrideEmbedderStackStateScope {
    pub heap_handle: Ptr<HeapHandle>,
}

impl rt::Destroy for OverrideEmbedderStackStateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OverrideEmbedderStackStateScope) { OverrideEmbedderStackStateScope::destroy(&*this) }
}

/// Testing interface for managed heaps that allows for controlling garbage
/// collection timings. Embedders should use this class when testing the
/// interaction of their code with incremental/concurrent garbage collection.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StandaloneTestingHeap {
    pub heap_handle: Ptr<HeapHandle>,
}
