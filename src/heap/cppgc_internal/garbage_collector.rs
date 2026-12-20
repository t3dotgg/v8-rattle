// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/garbage-collector.h

use crate::include::cppgc::common::EmbedderStackState;
use crate::lib::__optional::optional::optional_i32;
use crate::src::base::functional::function_ref::base_FunctionRef_fn_1cb19;
use crate::src::copies::lib::__optional::optional::optional_EmbedderStackState;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;

// GC interface that allows abstraction over the actual GC invocation. This is
// needed to mock/fake GC for testing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollector_vtable {
    pub CollectGarbage: unsafe fn(*mut GarbageCollector, GCConfig),
    pub StartIncrementalGarbageCollection: unsafe fn(*mut GarbageCollector, GCConfig),
    pub RetryAllocate: unsafe fn(*mut GarbageCollector, base_FunctionRef_fn_1cb19) -> bool,
    pub epoch: unsafe fn(*const GarbageCollector) -> usize,
    pub overridden_stack_state: unsafe fn(*const GarbageCollector) -> optional_EmbedderStackState,
    pub set_override_stack_state: unsafe fn(*mut GarbageCollector, EmbedderStackState),
    pub clear_overridden_stack_state: unsafe fn(*mut GarbageCollector),
    pub UpdateAllocationTimeout: unsafe fn(*mut GarbageCollector) -> optional_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollector {
    pub vptr: *const rt::Table,
}

pub static GarbageCollector_VTABLE: rt::Const<(rt::VTable<GarbageCollector_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GarbageCollector_vtable {
        CollectGarbage: |p0, p1| rt::pure_virtual(),
        StartIncrementalGarbageCollection: |p0, p1| rt::pure_virtual(),
        RetryAllocate: |p0, p1| rt::pure_virtual(),
        epoch: |p0| rt::pure_virtual(),
        overridden_stack_state: |p0| rt::pure_virtual(),
        set_override_stack_state: |p0, p1| rt::pure_virtual(),
        clear_overridden_stack_state: |p0| rt::pure_virtual(),
        UpdateAllocationTimeout: |p0| rt::pure_virtual(),
    },
},));

impl GarbageCollector {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const GarbageCollector_VTABLE.0.0.slots as *const rt::Table } }
}
