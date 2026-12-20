// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/weak-code-registry.cc, src/profiler/weak-code-registry.h

use crate::lib::__vector::vector::vector_CodeEntry_ptr;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::profiler::profile_generator::CodeEntry;

pub unsafe fn Untrack(entry: *mut CodeEntry) {
    let heap_object_location_address = CodeEntry::heap_object_location_address(entry);
    if !heap_object_location_address.is_null() {
        GlobalHandles::Destroy(*heap_object_location_address);
        *heap_object_location_address = std::ptr::null_mut::<usize>();
    }
}

impl WeakCodeRegistry {
    pub unsafe fn Track(this: *mut Self, entry: *mut CodeEntry, code: DirectHandle<AbstractCode>) {
        let handle = GlobalHandles::internal_Create_T_19_50ebd::<AbstractCode>(
            Isolate::global_handles((*this).isolate_),
            code.internal_op_deref_const_6bcd5(),
        );
        let heap_object_location_address = CodeEntry::heap_object_location_address(entry);
        *heap_object_location_address = handle.base.location();
        GlobalHandles::MakeWeak(heap_object_location_address);
        vector_CodeEntry_ptr::__Cr_push_back_T_7444b(&raw mut (*this).entries_, entry);
    }

    /// Removes all dead code objects from the registry, invoking the provided
    /// listener for each new CodeEntry that is no longer referenced on the heap
    /// (if set).
    pub unsafe fn Sweep(this: *mut Self, listener: *mut WeakCodeRegistry_Listener) {
        let mut alive_entries = vector_CodeEntry_ptr::new();
        let _alive_entries = rt::guard(&raw mut alive_entries);
        for entry in rt::values(
            vector_CodeEntry_ptr::begin(&raw mut (*this).entries_).__i_,
            vector_CodeEntry_ptr::end(&raw mut (*this).entries_).__i_,
        ) {
            // Mark the CodeEntry as being deleted on the heap if the heap object
            // location was nulled, indicating the object was freed.
            if (*CodeEntry::heap_object_location_address(entry)).is_null() {
                if !listener.is_null() {
                    ((**(listener as *const *const WeakCodeRegistry_Listener_vtable)).OnHeapObjectDeletion)(
                        listener, entry,
                    );
                }
            } else {
                vector_CodeEntry_ptr::__Cr_push_back_T_7444b(&raw mut alive_entries, entry);
            }
        }
        vector_CodeEntry_ptr::__Cr_op_assign_T_3184f(&raw mut (*this).entries_, &raw mut alive_entries);
    }

    /// Removes all heap object tracking from stored CodeEntries.
    pub unsafe fn Clear(this: *mut Self) {
        for entry in rt::values(
            vector_CodeEntry_ptr::begin(&raw mut (*this).entries_).__i_,
            vector_CodeEntry_ptr::end(&raw mut (*this).entries_).__i_,
        ) {
            Untrack(entry);
        }
        vector_CodeEntry_ptr::__Cr_clear_b473f(&raw mut (*this).entries_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCodeRegistry {
    pub isolate_: *mut Isolate,
    /// Invariant: Entries will always be removed here before the
    /// InstructionStreamMap is destroyed. CodeEntries should not be freed while
    /// their heap objects exist.
    pub entries_: vector_CodeEntry_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCodeRegistry_Listener_vtable {
    pub OnHeapObjectDeletion: unsafe fn(*mut WeakCodeRegistry_Listener, *mut CodeEntry),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCodeRegistry_Listener {
    pub vptr: *const rt::Table,
}

pub static WeakCodeRegistry_Listener_VTABLE: rt::Const<(rt::VTable<WeakCodeRegistry_Listener_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakCodeRegistry_Listener_vtable { OnHeapObjectDeletion: |p0, p1| rt::pure_virtual() },
    },));

impl WeakCodeRegistry_Listener {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const WeakCodeRegistry_Listener_VTABLE.0.0.slots as *const rt::Table }
    }
}

impl WeakCodeRegistry {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self { isolate_: isolate, entries_: vector_CodeEntry_ptr::new() }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::Clear(this);
        vector_CodeEntry_ptr::__Cr_dtor_6810b(&raw mut (*this).entries_);
    }
}
