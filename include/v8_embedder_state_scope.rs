// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-embedder-state-scope.h

use crate::lib::__memory::unique_ptr::unique_ptr_EmbedderState;

/// A StateTag represents a possible state of the embedder.
pub type EmbedderStateTag = u8;
pub mod embedder_state_tag {
    /// reserved
    pub const EMPTY: u8 = 0;
    pub const OTHER: u8 = 1;
}

/// A stack-allocated class that manages an embedder state on the isolate.
/// After an EmbedderState scope has been created, a new embedder state will be
/// pushed on the isolate stack.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderStateScope {
    pub embedder_state_: unique_ptr_EmbedderState,
}

impl rt::Destroy for EmbedderStateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut EmbedderStateScope) { EmbedderStateScope::dtor(this) }
}
