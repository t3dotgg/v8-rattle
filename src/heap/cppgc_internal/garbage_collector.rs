// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/garbage-collector.h

use std::ptr;
use crate::include::cppgc::common::EmbedderStackState;
use crate::lib::optional::optional_2;
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use rt::{Place as _, Ptr, Text as _};

/// GC interface that allows abstraction over the actual GC invocation. This is
/// needed to mock/fake GC for testing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollector {
    pub vptr: Ptr<rt::Table>,
}

impl GarbageCollector {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(GARBAGE_COLLECTOR_VTABLE)) } }

    /// Executes a garbage collection specified in config.
    #[inline(always)]
    pub unsafe fn collect_garbage(&self, p1: GCConfig) {
        ((*self.p().cast::<Ptr<GarbageCollectorVtable>>()).collect_garbage)(self.p().raw(), p1)
    }

    #[inline(always)]
    pub unsafe fn start_incremental_garbage_collection(&self, p1: GCConfig) {
        ((*self.p().cast::<Ptr<GarbageCollectorVtable>>()).start_incremental_garbage_collection)(self.p().raw(), p1)
    }

    #[inline(always)]
    pub unsafe fn retry_allocate(&self, allocate: FunctionRef<unsafe fn(usize) -> bool>) -> bool {
        ((*self.p().cast::<Ptr<GarbageCollectorVtable>>()).retry_allocate)(self.p().raw(), allocate)
    }

    /// The current epoch that the GC maintains. The epoch is increased on every
    /// GC invocation.
    #[inline(always)]
    pub unsafe fn epoch(&self) -> usize { ((*self.p().cast::<Ptr<GarbageCollectorVtable>>()).epoch)(self.p().raw()) }

    /// Returns if the stack state is overridden.
    #[inline(always)]
    pub unsafe fn overridden_stack_state(&self) -> optional_2<EmbedderStackState> {
        ((*self.p().cast::<Ptr<GarbageCollectorVtable>>()).overridden_stack_state)(self.p().raw())
    }

    /// These virtual methods are also present in class HeapBase.
    #[inline(always)]
    pub unsafe fn set_override_stack_state(&self, state: EmbedderStackState) {
        ((*self.p().cast::<Ptr<GarbageCollectorVtable>>()).set_override_stack_state)(self.p().raw(), state as i32)
    }

    #[inline(always)]
    pub unsafe fn clear_overridden_stack_state(&self) {
        ((*self.p().cast::<Ptr<GarbageCollectorVtable>>()).clear_overridden_stack_state)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn update_allocation_timeout(&self) -> optional_2<i32> {
        ((*self.p().cast::<Ptr<GarbageCollectorVtable>>()).update_allocation_timeout)(self.p().raw())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectorVtable {
    pub collect_garbage: unsafe fn(*mut GarbageCollector, GCConfig),
    pub start_incremental_garbage_collection: unsafe fn(*mut GarbageCollector, GCConfig),
    pub retry_allocate: unsafe fn(*mut GarbageCollector, FunctionRef<unsafe fn(usize) -> bool>) -> bool,
    pub epoch: unsafe fn(*const GarbageCollector) -> usize,
    pub overridden_stack_state: unsafe fn(*const GarbageCollector) -> optional_2<EmbedderStackState>,
    pub set_override_stack_state: unsafe fn(*mut GarbageCollector, i32),
    pub clear_overridden_stack_state: unsafe fn(*mut GarbageCollector),
    pub update_allocation_timeout: unsafe fn(*mut GarbageCollector) -> optional_2<i32>,
}

pub static GARBAGE_COLLECTOR_VTABLE: rt::Const<(rt::VTable<GarbageCollectorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
