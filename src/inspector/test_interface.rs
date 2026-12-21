// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/test-interface.cc

use crate::include::v8_inspector::V8Inspector;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn set_max_async_task_stacks_for_test(inspector: Ptr<V8Inspector>, limit: i32) {
    inspector.cast::<V8InspectorImpl>().debugger().set_max_async_task_stacks_for_test(limit);
}

pub unsafe fn dump_async_task_stacks_state_for_test(inspector: Ptr<V8Inspector>) {
    inspector.cast::<V8InspectorImpl>().debugger().dump_async_task_stacks_state_for_test();
}
