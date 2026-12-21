// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/weak-code-registry.cc, src/profiler/weak-code-registry.h

use std::ptr;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::profiler::profile_generator::CodeEntry;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCodeRegistry {
    pub isolate: Ptr<Isolate>,
    /// Invariant: Entries will always be removed here before the
    /// InstructionStreamMap is destroyed. CodeEntries should not be freed while
    /// their heap objects exist.
    pub entries: vector<Ptr<CodeEntry>, allocator<Ptr<CodeEntry>>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCodeRegistryListener {
    pub vptr: Ptr<rt::Table>,
}

impl WeakCodeRegistryListener {
    #[inline(always)]
    pub unsafe fn on_heap_object_deletion(&self, entry: Ptr<CodeEntry>) {
        ((*self.p().cast::<Ptr<WeakCodeRegistryListenerVtable>>()).on_heap_object_deletion)(self.p().raw(), entry.raw())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCodeRegistryListenerVtable {
    pub on_heap_object_deletion: unsafe fn(*mut WeakCodeRegistryListener, *mut CodeEntry),
}

impl WeakCodeRegistryListener {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(WEAK_CODE_REGISTRY_LISTENER_VTABLE)) } }
}

pub static WEAK_CODE_REGISTRY_LISTENER_VTABLE: rt::Const<(rt::VTable<WeakCodeRegistryListenerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WeakCodeRegistryListenerVtable { on_heap_object_deletion: |p0, p1| rt::pure_virtual() },
    },));

impl WeakCodeRegistry {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self { Self { isolate, entries: vector::new() } }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.clear();
        self.entries.destroy();
    }
}

pub unsafe fn untrack(entry: Ptr<CodeEntry>) {
    let heap_object_location_address = entry.heap_object_location_address();
    if !heap_object_location_address.is_null() {
        GlobalHandles::destroy_with_location(*heap_object_location_address);
        *heap_object_location_address.m() = Ptr::null();
    }
}

impl WeakCodeRegistry {
    pub unsafe fn track(&self, entry: Ptr<CodeEntry>, code: DirectHandle<AbstractCode>) {
        rt::dcheck!((*entry.heap_object_location_address()).is_null());
        let handle = self.isolate.global_handles().create(code.deref());
        let heap_object_location_address = entry.heap_object_location_address();
        *heap_object_location_address.m() = handle.base.location();
        GlobalHandles::make_weak(heap_object_location_address);
        self.entries.push_back_copy(entry);
    }

    /// Removes all dead code objects from the registry, invoking the provided
    /// listener for each new CodeEntry that is no longer referenced on the heap
    /// (if set).
    pub unsafe fn sweep(&self, listener: Ptr<WeakCodeRegistryListener>) {
        rt::scoped!(
            vector<Ptr<CodeEntry>, allocator<Ptr<CodeEntry>>>,
            alive_entries = vector::<Ptr<CodeEntry>, allocator<Ptr<CodeEntry>>>::new()
        );
        for entry in rt::values(self.entries.begin_mut().__i, self.entries.end_mut().__i) {
            // Mark the CodeEntry as being deleted on the heap if the heap object
            // location was nulled, indicating the object was freed.
            if (*entry.heap_object_location_address()).is_null() {
                if !listener.is_null() {
                    listener.on_heap_object_deletion(entry);
                }
            } else {
                alive_entries.push_back_copy(entry);
            }
        }
        self.entries.assign_move(alive_entries.p());
    }

    /// Removes all heap object tracking from stored CodeEntries.
    pub unsafe fn clear(&self) {
        for entry in rt::values(self.entries.begin_mut().__i, self.entries.end_mut().__i) {
            untrack(entry);
        }
        self.entries.clear();
    }
}
