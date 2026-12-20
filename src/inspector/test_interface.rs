// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/test-interface.cc

use crate::include::v8_inspector::V8Inspector;
use crate::src::inspector::v8_debugger::V8Debugger;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;

pub unsafe fn set_max_async_task_stacks_for_test(inspector: *mut V8Inspector, limit: i32) {
    V8Debugger::set_max_async_task_stacks_for_test(V8InspectorImpl::debugger(inspector as *mut V8InspectorImpl), limit);
}

pub unsafe fn dump_async_task_stacks_state_for_test(inspector: *mut V8Inspector) {
    V8Debugger::dump_async_task_stacks_state_for_test(V8InspectorImpl::debugger(inspector as *mut V8InspectorImpl));
}
