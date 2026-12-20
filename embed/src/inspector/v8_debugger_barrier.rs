// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-debugger-barrier.cc, src/inspector/v8-debugger-barrier.h
// What libv8.so has in another form than src/inspector/v8_debugger_barrier.rs, or alone.

use super::*;
use crate::include::v8_inspector::V8InspectorClientVtable;

impl V8DebuggerBarrier {
    pub unsafe fn destroy(this: *mut Self) {
        ((**((*this).m_client as *const *const V8InspectorClientVtable)).run_if_waiting_for_debugger)(
            (*this).m_client,
            (*this).m_context_group_id,
        );
    }
}
