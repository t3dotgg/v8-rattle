// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/common.h

/// *
/// Indicator for the stack state of the embedder.
pub type EmbedderStackState = i32;
pub mod embedder_stack_state {
    /// *
    /// Stack may contain interesting heap pointers.
    pub const kMayContainHeapPointers: i32 = 0;
    /// *
    /// Stack does not contain any interesting heap pointers.
    pub const kNoHeapPointers: i32 = 1;
}

/// *
/// A stack-allocated scope that sets the current thread's stack start address
/// for conservative stack scanning and restores the previous stack start on
/// destruction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackStartScope {
    pub previous_stack_start_: *mut rt::c_void,
}

impl rt::Destroy for StackStartScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut StackStartScope) { StackStartScope::dtor(this) }
}
