// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-debugger-barrier.cc, src/inspector/v8-debugger-barrier.h

use crate::include::v8_inspector::{V8InspectorClient, V8InspectorClient_vtable};

impl V8DebuggerBarrier {
    pub unsafe fn ctor(this: *mut Self, client: *mut V8InspectorClient, contextGroupId: i32) {
        (*this).m_client = client;
        (*this).m_contextGroupId = contextGroupId;
    }

    pub unsafe fn dtor(this: *mut Self) {
        ((**((*this).m_client as *const *const V8InspectorClient_vtable)).runIfWaitingForDebugger)(
            (*this).m_client,
            (*this).m_contextGroupId,
        );
    }
}

/// This class is used to synchronize multiple sessions issuing
/// `Runtime.runIfWaitingForDebbuger` so that the global client
/// `runIfWaitingForDebugger` method is only invoked when all
/// sessions have invoked `Runtime.runIfWaitingForDebugger`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DebuggerBarrier {
    pub m_client: *mut V8InspectorClient,
    pub m_contextGroupId: i32,
}
