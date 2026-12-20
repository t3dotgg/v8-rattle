// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/garbage-collector.h

use crate::include::cppgc::common::EmbedderStackState;
use crate::lib::optional::optional;
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;

/// GC interface that allows abstraction over the actual GC invocation. This is
/// needed to mock/fake GC for testing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollector {
    pub vptr: *const rt::Table,
}

impl GarbageCollector {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const GARBAGE_COLLECTOR_VTABLE.0.0.slots as *const rt::Table } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectorVtable {
    pub collect_garbage: unsafe fn(*mut GarbageCollector, GCConfig),
    pub start_incremental_garbage_collection: unsafe fn(*mut GarbageCollector, GCConfig),
    pub retry_allocate: unsafe fn(*mut GarbageCollector, FunctionRef<unsafe fn(usize) -> bool>) -> bool,
    pub epoch: unsafe fn(*const GarbageCollector) -> usize,
    pub overridden_stack_state: unsafe fn(*const GarbageCollector) -> optional<EmbedderStackState>,
    pub set_override_stack_state: unsafe fn(*mut GarbageCollector, i32),
    pub clear_overridden_stack_state: unsafe fn(*mut GarbageCollector),
    pub update_allocation_timeout: unsafe fn(*mut GarbageCollector) -> optional<i32>,
}

pub static GARBAGE_COLLECTOR_VTABLE: rt::Const<(rt::VTable<GarbageCollectorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GarbageCollectorVtable {
        collect_garbage: |p0, p1| rt::pure_virtual(),
        start_incremental_garbage_collection: |p0, p1| rt::pure_virtual(),
        retry_allocate: |p0, p1| rt::pure_virtual(),
        epoch: |p0| rt::pure_virtual(),
        overridden_stack_state: |p0| rt::pure_virtual(),
        set_override_stack_state: |p0, p1| rt::pure_virtual(),
        clear_overridden_stack_state: |p0| rt::pure_virtual(),
        update_allocation_timeout: |p0| rt::pure_virtual(),
    },
},));
