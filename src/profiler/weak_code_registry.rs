// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/weak-code-registry.cc, src/profiler/weak-code-registry.h

use crate::lib::vector::VectorCodeEntry;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::profiler::profile_generator::CodeEntry;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCodeRegistry {
    pub isolate: *mut Isolate,
    /// Invariant: Entries will always be removed here before the
    /// InstructionStreamMap is destroyed. CodeEntries should not be freed while
    /// their heap objects exist.
    pub entries: VectorCodeEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCodeRegistryListener {
    pub vptr: *const rt::Table,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCodeRegistryListenerVtable {
    pub on_heap_object_deletion: unsafe fn(*mut WeakCodeRegistryListener, *mut CodeEntry),
}

impl WeakCodeRegistryListener {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const WEAK_CODE_REGISTRY_LISTENER_VTABLE.0.0.slots as *const rt::Table }
    }
}

pub static WEAK_CODE_REGISTRY_LISTENER_VTABLE: rt::Const<(rt::VTable<WeakCodeRegistryListenerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakCodeRegistryListenerVtable { on_heap_object_deletion: |p0, p1| rt::pure_virtual() },
    },));

impl WeakCodeRegistry {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self { isolate, entries: VectorCodeEntry::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::clear(this);
        VectorCodeEntry::destroy(&raw mut (*this).entries);
    }
}

pub unsafe fn untrack(entry: *mut CodeEntry) {
    let heap_object_location_address = CodeEntry::heap_object_location_address(entry);
    if !heap_object_location_address.is_null() {
        GlobalHandles::destroy_with_location(*heap_object_location_address);
        *heap_object_location_address = std::ptr::null_mut::<usize>();
    }
}

impl WeakCodeRegistry {
    pub unsafe fn track(this: *mut Self, entry: *mut CodeEntry, code: DirectHandle<AbstractCode>) {
        let handle = GlobalHandles::create::<AbstractCode>(Isolate::global_handles((*this).isolate), code.deref());
        let heap_object_location_address = CodeEntry::heap_object_location_address(entry);
        *heap_object_location_address = handle.base.location();
        GlobalHandles::make_weak(heap_object_location_address);
        VectorCodeEntry::push_back(&raw mut (*this).entries, entry);
    }

    /// Removes all dead code objects from the registry, invoking the provided
    /// listener for each new CodeEntry that is no longer referenced on the heap
    /// (if set).
    pub unsafe fn sweep(this: *mut Self, listener: *mut WeakCodeRegistryListener) {
        rt::scoped!(VectorCodeEntry, alive_entries = VectorCodeEntry::new());
        for entry in rt::values(
            VectorCodeEntry::begin(&raw mut (*this).entries).__i,
            VectorCodeEntry::end(&raw mut (*this).entries).__i,
        ) {
            // Mark the CodeEntry as being deleted on the heap if the heap object
            // location was nulled, indicating the object was freed.
            if (*CodeEntry::heap_object_location_address(entry)).is_null() {
                if !listener.is_null() {
                    ((**(listener as *const *const WeakCodeRegistryListenerVtable)).on_heap_object_deletion)(
                        listener, entry,
                    );
                }
            } else {
                VectorCodeEntry::push_back(&raw mut alive_entries, entry);
            }
        }
        VectorCodeEntry::assign_move(&raw mut (*this).entries, &raw mut alive_entries);
    }

    /// Removes all heap object tracking from stored CodeEntries.
    pub unsafe fn clear(this: *mut Self) {
        for entry in rt::values(
            VectorCodeEntry::begin(&raw mut (*this).entries).__i,
            VectorCodeEntry::end(&raw mut (*this).entries).__i,
        ) {
            untrack(entry);
        }
        VectorCodeEntry::clear(&raw mut (*this).entries);
    }
}
