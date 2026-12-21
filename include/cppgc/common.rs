// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/common.h

use rt::{Place as _, Ptr, Text as _};

/// Indicator for the stack state of the embedder.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EmbedderStackState {
    /// Stack may contain interesting heap pointers.
    MayContainHeapPointers,
    /// Stack does not contain any interesting heap pointers.
    NoHeapPointers,
}

impl EmbedderStackState {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::MayContainHeapPointers as i32 || number > Self::NoHeapPointers as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// A stack-allocated scope that sets the current thread's stack start address
/// for conservative stack scanning and restores the previous stack start on
/// destruction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackStartScope {
    pub previous_stack_start: Ptr<rt::c_void>,
}

impl rt::Destroy for StackStartScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut StackStartScope) { StackStartScope::destroy(&*this) }
}
