// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/weak-object-worklists.cc, src/heap/weak-object-worklists.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::heap::base::worklist::{
    Worklist, WorklistEphemeronHashTable64, WorklistHeapObjectAndSlot, WorklistJSFunction, WorklistJSWeakRef,
    WorklistLocal, WorklistLocalEphemeronHashTable64, WorklistLocalHeapObjectAndSlot, WorklistLocalJSFunction,
    WorklistLocalJSWeakRef, WorklistLocalSharedFunctionInfo, WorklistLocalTransitionArray,
    WorklistLocalTrustedObjectAndSlot, WorklistLocalWeakCell, WorklistSharedFunctionInfo, WorklistTransitionArray,
    WorklistTrustedObjectAndSlot, WorklistWeakCell,
};
use crate::src::objects::code::Code;
use crate::src::objects::compressed_slots::New_3;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ephemeron {
    pub key: TaggedHeapObject,
    pub value: TaggedHeapObject,
}

impl Ephemeron {
    #[inline]
    pub unsafe fn new() -> Self { Self { key: TaggedHeapObject::new(), value: TaggedHeapObject::new() } }
}

/// SlotType will be HeapObjectSlot, which is defined in "globals.h" as an
/// incomplete type. Its definition depends on whether pointer compression
/// is used. It needs to be defined before this type is used.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectAndSlotPOD<TSlotType> {
    pub heap_object: TaggedHeapObject,
    pub slot: TSlotType,
}

impl<TSlotType: Copy> HeapObjectAndSlotPOD<TSlotType> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        TSlotType: New_3,
    {
        Self { heap_object: TaggedHeapObject::new(), slot: <TSlotType as New_3>::new() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectAndCode {
    pub heap_object: TaggedHeapObject,
    pub code: Tagged<Code>,
}

impl HeapObjectAndCode {
    #[inline]
    pub unsafe fn new() -> Self { Self { heap_object: TaggedHeapObject::new(), code: <Tagged<Code>>::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchHandleAndCode {
    pub dispatch_handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
    pub code: Tagged<Code>,
}

impl DispatchHandleAndCode {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { dispatch_handle: rt::zeroed!(StrongAlias<JSDispatchHandleAliasTag, u32>), code: <Tagged<Code>>::new() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakObjects {
    pub transition_arrays: WorklistTransitionArray,
    pub ephemeron_hash_tables: WorklistEphemeronHashTable64,
    pub current_ephemerons: Worklist<Ephemeron, 64>,
    pub next_ephemerons: Worklist<Ephemeron, 64>,
    pub weak_references_trivial: WorklistHeapObjectAndSlot,
    pub weak_references_non_trivial: WorklistHeapObjectAndSlot,
    pub weak_references_non_trivial_unmarked: WorklistHeapObjectAndSlot,
    pub weak_references_trusted: WorklistTrustedObjectAndSlot,
    pub weak_objects_in_code: Worklist<HeapObjectAndCode, 64>,
    pub weak_dispatch_handles_in_code: Worklist<DispatchHandleAndCode, 64>,
    pub js_weak_refs: WorklistJSWeakRef,
    pub weak_cells: WorklistWeakCell,
    pub code_flushing_candidates: WorklistSharedFunctionInfo,
    pub flushed_js_functions: WorklistJSFunction,
}

impl WeakObjects {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WorklistTransitionArray::construct(&raw mut (*this).transition_arrays);
        WorklistEphemeronHashTable64::construct(&raw mut (*this).ephemeron_hash_tables);
        Worklist::<Ephemeron, 64>::construct(&raw mut (*this).current_ephemerons);
        Worklist::<Ephemeron, 64>::construct(&raw mut (*this).next_ephemerons);
        WorklistHeapObjectAndSlot::construct(&raw mut (*this).weak_references_trivial);
        WorklistHeapObjectAndSlot::construct(&raw mut (*this).weak_references_non_trivial);
        WorklistHeapObjectAndSlot::construct(&raw mut (*this).weak_references_non_trivial_unmarked);
        WorklistTrustedObjectAndSlot::construct(&raw mut (*this).weak_references_trusted);
        Worklist::<HeapObjectAndCode, 64>::construct(&raw mut (*this).weak_objects_in_code);
        Worklist::<DispatchHandleAndCode, 64>::construct(&raw mut (*this).weak_dispatch_handles_in_code);
        WorklistJSWeakRef::construct(&raw mut (*this).js_weak_refs);
        WorklistWeakCell::construct(&raw mut (*this).weak_cells);
        WorklistSharedFunctionInfo::construct(&raw mut (*this).code_flushing_candidates);
        WorklistJSFunction::construct(&raw mut (*this).flushed_js_functions);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WorklistJSFunction::destroy(&raw mut (*this).flushed_js_functions);
        WorklistSharedFunctionInfo::destroy(&raw mut (*this).code_flushing_candidates);
        WorklistWeakCell::destroy(&raw mut (*this).weak_cells);
        WorklistJSWeakRef::destroy(&raw mut (*this).js_weak_refs);
        Worklist::<DispatchHandleAndCode, 64>::destroy(&raw mut (*this).weak_dispatch_handles_in_code);
        Worklist::<HeapObjectAndCode, 64>::destroy(&raw mut (*this).weak_objects_in_code);
        WorklistTrustedObjectAndSlot::destroy(&raw mut (*this).weak_references_trusted);
        WorklistHeapObjectAndSlot::destroy(&raw mut (*this).weak_references_non_trivial_unmarked);
        WorklistHeapObjectAndSlot::destroy(&raw mut (*this).weak_references_non_trivial);
        WorklistHeapObjectAndSlot::destroy(&raw mut (*this).weak_references_trivial);
        Worklist::<Ephemeron, 64>::destroy(&raw mut (*this).next_ephemerons);
        Worklist::<Ephemeron, 64>::destroy(&raw mut (*this).current_ephemerons);
        WorklistEphemeronHashTable64::destroy(&raw mut (*this).ephemeron_hash_tables);
        WorklistTransitionArray::destroy(&raw mut (*this).transition_arrays);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakObjectsLocal {
    pub transition_arrays_local: WorklistLocalTransitionArray,
    pub ephemeron_hash_tables_local: WorklistLocalEphemeronHashTable64,
    pub current_ephemerons_local: WorklistLocal<Ephemeron, 64>,
    pub next_ephemerons_local: WorklistLocal<Ephemeron, 64>,
    pub weak_references_trivial_local: WorklistLocalHeapObjectAndSlot,
    pub weak_references_non_trivial_local: WorklistLocalHeapObjectAndSlot,
    pub weak_references_non_trivial_unmarked_local: WorklistLocalHeapObjectAndSlot,
    pub weak_references_trusted_local: WorklistLocalTrustedObjectAndSlot,
    pub weak_objects_in_code_local: WorklistLocal<HeapObjectAndCode, 64>,
    pub weak_dispatch_handles_in_code_local: WorklistLocal<DispatchHandleAndCode, 64>,
    pub js_weak_refs_local: WorklistLocalJSWeakRef,
    pub weak_cells_local: WorklistLocalWeakCell,
    pub code_flushing_candidates_local: WorklistLocalSharedFunctionInfo,
    pub flushed_js_functions_local: WorklistLocalJSFunction,
}

impl rt::Destroy for WeakObjectsLocal {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakObjectsLocal) { WeakObjectsLocal::destroy(this) }
}

impl WeakObjectsLocal {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WorklistLocalJSFunction::destroy(&raw mut (*this).flushed_js_functions_local);
        WorklistLocalSharedFunctionInfo::destroy(&raw mut (*this).code_flushing_candidates_local);
        WorklistLocalWeakCell::destroy(&raw mut (*this).weak_cells_local);
        WorklistLocalJSWeakRef::destroy(&raw mut (*this).js_weak_refs_local);
        WorklistLocal::<DispatchHandleAndCode, 64>::destroy(&raw mut (*this).weak_dispatch_handles_in_code_local);
        WorklistLocal::<HeapObjectAndCode, 64>::destroy(&raw mut (*this).weak_objects_in_code_local);
        WorklistLocalTrustedObjectAndSlot::destroy(&raw mut (*this).weak_references_trusted_local);
        WorklistLocalHeapObjectAndSlot::destroy(&raw mut (*this).weak_references_non_trivial_unmarked_local);
        WorklistLocalHeapObjectAndSlot::destroy(&raw mut (*this).weak_references_non_trivial_local);
        WorklistLocalHeapObjectAndSlot::destroy(&raw mut (*this).weak_references_trivial_local);
        WorklistLocal::<Ephemeron, 64>::destroy(&raw mut (*this).next_ephemerons_local);
        WorklistLocal::<Ephemeron, 64>::destroy(&raw mut (*this).current_ephemerons_local);
        WorklistLocalEphemeronHashTable64::destroy(&raw mut (*this).ephemeron_hash_tables_local);
        WorklistLocalTransitionArray::destroy(&raw mut (*this).transition_arrays_local);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for WeakObjectsLocal {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { WeakObjectsLocal::destroy(this) }
}

impl WeakObjectsLocal {
    pub unsafe fn construct(this: *mut Self, weak_objects: *mut WeakObjects) {
        (*this).transition_arrays_local = WorklistLocalTransitionArray::new(&raw mut (*weak_objects).transition_arrays);
        (*this).ephemeron_hash_tables_local =
            WorklistLocalEphemeronHashTable64::new(&raw mut (*weak_objects).ephemeron_hash_tables);
        (*this).current_ephemerons_local =
            WorklistLocal::<Ephemeron, 64>::new(&raw mut (*weak_objects).current_ephemerons);
        (*this).next_ephemerons_local = WorklistLocal::<Ephemeron, 64>::new(&raw mut (*weak_objects).next_ephemerons);
        (*this).weak_references_trivial_local =
            WorklistLocalHeapObjectAndSlot::new(&raw mut (*weak_objects).weak_references_trivial);
        (*this).weak_references_non_trivial_local =
            WorklistLocalHeapObjectAndSlot::new(&raw mut (*weak_objects).weak_references_non_trivial);
        (*this).weak_references_non_trivial_unmarked_local =
            WorklistLocalHeapObjectAndSlot::new(&raw mut (*weak_objects).weak_references_non_trivial_unmarked);
        (*this).weak_references_trusted_local =
            WorklistLocalTrustedObjectAndSlot::new(&raw mut (*weak_objects).weak_references_trusted);
        (*this).weak_objects_in_code_local =
            WorklistLocal::<HeapObjectAndCode, 64>::new(&raw mut (*weak_objects).weak_objects_in_code);
        (*this).weak_dispatch_handles_in_code_local =
            WorklistLocal::<DispatchHandleAndCode, 64>::new(&raw mut (*weak_objects).weak_dispatch_handles_in_code);
        (*this).js_weak_refs_local = WorklistLocalJSWeakRef::new(&raw mut (*weak_objects).js_weak_refs);
        (*this).weak_cells_local = WorklistLocalWeakCell::new(&raw mut (*weak_objects).weak_cells);
        (*this).code_flushing_candidates_local =
            WorklistLocalSharedFunctionInfo::new(&raw mut (*weak_objects).code_flushing_candidates);
        (*this).flushed_js_functions_local =
            WorklistLocalJSFunction::new(&raw mut (*weak_objects).flushed_js_functions);
    }

    pub unsafe fn publish(this: *mut Self) {
        WorklistLocalTransitionArray::publish(&raw mut (*this).transition_arrays_local);
        WorklistLocalEphemeronHashTable64::publish(&raw mut (*this).ephemeron_hash_tables_local);
        WorklistLocal::<Ephemeron, 64>::publish(&raw mut (*this).current_ephemerons_local);
        WorklistLocal::<Ephemeron, 64>::publish(&raw mut (*this).next_ephemerons_local);
        WorklistLocalHeapObjectAndSlot::publish(&raw mut (*this).weak_references_trivial_local);
        WorklistLocalHeapObjectAndSlot::publish(&raw mut (*this).weak_references_non_trivial_local);
        WorklistLocalHeapObjectAndSlot::publish(&raw mut (*this).weak_references_non_trivial_unmarked_local);
        WorklistLocalTrustedObjectAndSlot::publish(&raw mut (*this).weak_references_trusted_local);
        WorklistLocal::<HeapObjectAndCode, 64>::publish(&raw mut (*this).weak_objects_in_code_local);
        WorklistLocal::<DispatchHandleAndCode, 64>::publish(&raw mut (*this).weak_dispatch_handles_in_code_local);
        WorklistLocalJSWeakRef::publish(&raw mut (*this).js_weak_refs_local);
        WorklistLocalWeakCell::publish(&raw mut (*this).weak_cells_local);
        WorklistLocalSharedFunctionInfo::publish(&raw mut (*this).code_flushing_candidates_local);
        WorklistLocalJSFunction::publish(&raw mut (*this).flushed_js_functions_local);
    }
}

impl WeakObjects {
    pub unsafe fn clear(this: *mut Self) {
        WorklistTransitionArray::clear(&raw mut (*this).transition_arrays);
        WorklistEphemeronHashTable64::clear(&raw mut (*this).ephemeron_hash_tables);
        Worklist::<Ephemeron, 64>::clear(&raw mut (*this).current_ephemerons);
        Worklist::<Ephemeron, 64>::clear(&raw mut (*this).next_ephemerons);
        WorklistHeapObjectAndSlot::clear(&raw mut (*this).weak_references_trivial);
        WorklistHeapObjectAndSlot::clear(&raw mut (*this).weak_references_non_trivial);
        WorklistHeapObjectAndSlot::clear(&raw mut (*this).weak_references_non_trivial_unmarked);
        WorklistTrustedObjectAndSlot::clear(&raw mut (*this).weak_references_trusted);
        Worklist::<HeapObjectAndCode, 64>::clear(&raw mut (*this).weak_objects_in_code);
        Worklist::<DispatchHandleAndCode, 64>::clear(&raw mut (*this).weak_dispatch_handles_in_code);
        WorklistJSWeakRef::clear(&raw mut (*this).js_weak_refs);
        WorklistWeakCell::clear(&raw mut (*this).weak_cells);
        WorklistSharedFunctionInfo::clear(&raw mut (*this).code_flushing_candidates);
        WorklistJSFunction::clear(&raw mut (*this).flushed_js_functions);
    }
}
