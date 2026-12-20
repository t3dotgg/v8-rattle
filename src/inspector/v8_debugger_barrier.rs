// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-debugger-barrier.cc, src/inspector/v8-debugger-barrier.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::include::v8_inspector::{V8InspectorClient, V8InspectorClientVtable};

/// This class is used to synchronize multiple sessions issuing
/// `Runtime.runIfWaitingForDebbuger` so that the global client
/// `runIfWaitingForDebugger` method is only invoked when all
/// sessions have invoked `Runtime.runIfWaitingForDebugger`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DebuggerBarrier {
    pub m_client: *mut V8InspectorClient,
    pub m_context_group_id: i32,
}

impl V8DebuggerBarrier {
    pub unsafe fn construct(this: *mut Self, client: *mut V8InspectorClient, context_group_id: i32) {
        (*this).m_client = client;
        (*this).m_context_group_id = context_group_id;
    }

    pub unsafe fn destroy(this: *mut Self) {
        ((**((*this).m_client as *const *const V8InspectorClientVtable)).run_if_waiting_for_debugger)(
            (*this).m_client,
            (*this).m_context_group_id,
        );
    }
}

impl Destroy<(), (), (), 0, 0, 0> for V8DebuggerBarrier {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { V8DebuggerBarrier::destroy(this) }
}
