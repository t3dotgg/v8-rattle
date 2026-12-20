// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/weak-object-worklists.cc, src/heap/weak-object-worklists.h

use crate::include::v8_maybe::Destroy;
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::heap::base::worklist::{Worklist, WorklistLocal};
use crate::src::objects::code::Code;
use crate::src::objects::compressed_slots::{CompressedHeapObjectSlot, ProtectedMaybeObjectSlot};
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_weak_refs::{JSWeakRef, WeakCell};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::objects::transitions::TransitionArray;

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

pub type HeapObjectAndSlot = HeapObjectAndSlotPOD<CompressedHeapObjectSlot>;

impl<TSlotType: Copy> HeapObjectAndSlotPOD<TSlotType> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        TSlotType: New,
    {
        Self { heap_object: TaggedHeapObject::new(), slot: <TSlotType as New>::new() }
    }
}

pub type TrustedObjectAndSlot = HeapObjectAndSlotPOD<ProtectedMaybeObjectSlot>;

pub trait New: Sized {
    unsafe fn new() -> Self;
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
    pub dispatch_handle: JSDispatchHandle,
    pub code: Tagged<Code>,
}

impl DispatchHandleAndCode {
    #[inline]
    pub unsafe fn new() -> Self { Self { dispatch_handle: rt::zeroed!(JSDispatchHandle), code: <Tagged<Code>>::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakObjects {
    pub transition_arrays: Worklist<Tagged<TransitionArray>, 64>,
    pub ephemeron_hash_tables: Worklist<Tagged<EphemeronHashTable>, 64>,
    pub current_ephemerons: Worklist<Ephemeron, 64>,
    pub next_ephemerons: Worklist<Ephemeron, 64>,
    pub weak_references_trivial: Worklist<HeapObjectAndSlot, 64>,
    pub weak_references_non_trivial: Worklist<HeapObjectAndSlot, 64>,
    pub weak_references_non_trivial_unmarked: Worklist<HeapObjectAndSlot, 64>,
    pub weak_references_trusted: Worklist<TrustedObjectAndSlot, 64>,
    pub weak_objects_in_code: Worklist<HeapObjectAndCode, 64>,
    pub weak_dispatch_handles_in_code: Worklist<DispatchHandleAndCode, 64>,
    pub js_weak_refs: Worklist<Tagged<JSWeakRef>, 64>,
    pub weak_cells: Worklist<Tagged<WeakCell>, 64>,
    pub code_flushing_candidates: Worklist<Tagged<SharedFunctionInfo>, 64>,
    pub flushed_js_functions: Worklist<Tagged<JSFunction>, 64>,
}

impl WeakObjects {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Worklist::<Tagged<TransitionArray>, 64>::construct(&raw mut (*this).transition_arrays);
        Worklist::<Tagged<EphemeronHashTable>, 64>::construct(&raw mut (*this).ephemeron_hash_tables);
        Worklist::<Ephemeron, 64>::construct(&raw mut (*this).current_ephemerons);
        Worklist::<Ephemeron, 64>::construct(&raw mut (*this).next_ephemerons);
        Worklist::<HeapObjectAndSlot, 64>::construct(&raw mut (*this).weak_references_trivial);
        Worklist::<HeapObjectAndSlot, 64>::construct(&raw mut (*this).weak_references_non_trivial);
        Worklist::<HeapObjectAndSlot, 64>::construct(&raw mut (*this).weak_references_non_trivial_unmarked);
        Worklist::<TrustedObjectAndSlot, 64>::construct(&raw mut (*this).weak_references_trusted);
        Worklist::<HeapObjectAndCode, 64>::construct(&raw mut (*this).weak_objects_in_code);
        Worklist::<DispatchHandleAndCode, 64>::construct(&raw mut (*this).weak_dispatch_handles_in_code);
        Worklist::<Tagged<JSWeakRef>, 64>::construct(&raw mut (*this).js_weak_refs);
        Worklist::<Tagged<WeakCell>, 64>::construct(&raw mut (*this).weak_cells);
        Worklist::<Tagged<SharedFunctionInfo>, 64>::construct(&raw mut (*this).code_flushing_candidates);
        Worklist::<Tagged<JSFunction>, 64>::construct(&raw mut (*this).flushed_js_functions);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Worklist::<Tagged<JSFunction>, 64>::destroy(&raw mut (*this).flushed_js_functions);
        Worklist::<Tagged<SharedFunctionInfo>, 64>::destroy(&raw mut (*this).code_flushing_candidates);
        Worklist::<Tagged<WeakCell>, 64>::destroy(&raw mut (*this).weak_cells);
        Worklist::<Tagged<JSWeakRef>, 64>::destroy(&raw mut (*this).js_weak_refs);
        Worklist::<DispatchHandleAndCode, 64>::destroy(&raw mut (*this).weak_dispatch_handles_in_code);
        Worklist::<HeapObjectAndCode, 64>::destroy(&raw mut (*this).weak_objects_in_code);
        Worklist::<TrustedObjectAndSlot, 64>::destroy(&raw mut (*this).weak_references_trusted);
        Worklist::<HeapObjectAndSlot, 64>::destroy(&raw mut (*this).weak_references_non_trivial_unmarked);
        Worklist::<HeapObjectAndSlot, 64>::destroy(&raw mut (*this).weak_references_non_trivial);
        Worklist::<HeapObjectAndSlot, 64>::destroy(&raw mut (*this).weak_references_trivial);
        Worklist::<Ephemeron, 64>::destroy(&raw mut (*this).next_ephemerons);
        Worklist::<Ephemeron, 64>::destroy(&raw mut (*this).current_ephemerons);
        Worklist::<Tagged<EphemeronHashTable>, 64>::destroy(&raw mut (*this).ephemeron_hash_tables);
        Worklist::<Tagged<TransitionArray>, 64>::destroy(&raw mut (*this).transition_arrays);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakObjectsLocal {
    pub transition_arrays_local: WorklistLocal<Tagged<TransitionArray>, 64>,
    pub ephemeron_hash_tables_local: WorklistLocal<Tagged<EphemeronHashTable>, 64>,
    pub current_ephemerons_local: WorklistLocal<Ephemeron, 64>,
    pub next_ephemerons_local: WorklistLocal<Ephemeron, 64>,
    pub weak_references_trivial_local: WorklistLocal<HeapObjectAndSlot, 64>,
    pub weak_references_non_trivial_local: WorklistLocal<HeapObjectAndSlot, 64>,
    pub weak_references_non_trivial_unmarked_local: WorklistLocal<HeapObjectAndSlot, 64>,
    pub weak_references_trusted_local: WorklistLocal<TrustedObjectAndSlot, 64>,
    pub weak_objects_in_code_local: WorklistLocal<HeapObjectAndCode, 64>,
    pub weak_dispatch_handles_in_code_local: WorklistLocal<DispatchHandleAndCode, 64>,
    pub js_weak_refs_local: WorklistLocal<Tagged<JSWeakRef>, 64>,
    pub weak_cells_local: WorklistLocal<Tagged<WeakCell>, 64>,
    pub code_flushing_candidates_local: WorklistLocal<Tagged<SharedFunctionInfo>, 64>,
    pub flushed_js_functions_local: WorklistLocal<Tagged<JSFunction>, 64>,
}

impl rt::Destroy for WeakObjectsLocal {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakObjectsLocal) { WeakObjectsLocal::destroy(this) }
}

impl WeakObjectsLocal {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WorklistLocal::<Tagged<JSFunction>, 64>::destroy(&raw mut (*this).flushed_js_functions_local);
        WorklistLocal::<Tagged<SharedFunctionInfo>, 64>::destroy(&raw mut (*this).code_flushing_candidates_local);
        WorklistLocal::<Tagged<WeakCell>, 64>::destroy(&raw mut (*this).weak_cells_local);
        WorklistLocal::<Tagged<JSWeakRef>, 64>::destroy(&raw mut (*this).js_weak_refs_local);
        WorklistLocal::<DispatchHandleAndCode, 64>::destroy(&raw mut (*this).weak_dispatch_handles_in_code_local);
        WorklistLocal::<HeapObjectAndCode, 64>::destroy(&raw mut (*this).weak_objects_in_code_local);
        WorklistLocal::<TrustedObjectAndSlot, 64>::destroy(&raw mut (*this).weak_references_trusted_local);
        WorklistLocal::<HeapObjectAndSlot, 64>::destroy(&raw mut (*this).weak_references_non_trivial_unmarked_local);
        WorklistLocal::<HeapObjectAndSlot, 64>::destroy(&raw mut (*this).weak_references_non_trivial_local);
        WorklistLocal::<HeapObjectAndSlot, 64>::destroy(&raw mut (*this).weak_references_trivial_local);
        WorklistLocal::<Ephemeron, 64>::destroy(&raw mut (*this).next_ephemerons_local);
        WorklistLocal::<Ephemeron, 64>::destroy(&raw mut (*this).current_ephemerons_local);
        WorklistLocal::<Tagged<EphemeronHashTable>, 64>::destroy(&raw mut (*this).ephemeron_hash_tables_local);
        WorklistLocal::<Tagged<TransitionArray>, 64>::destroy(&raw mut (*this).transition_arrays_local);
    }
}

rt::forward!(WeakObjectsLocal as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl WeakObjectsLocal {
    pub unsafe fn construct(this: *mut Self, weak_objects: *mut WeakObjects) {
        (*this).transition_arrays_local =
            WorklistLocal::<Tagged<TransitionArray>, 64>::new(&raw mut (*weak_objects).transition_arrays);
        (*this).ephemeron_hash_tables_local =
            WorklistLocal::<Tagged<EphemeronHashTable>, 64>::new(&raw mut (*weak_objects).ephemeron_hash_tables);
        (*this).current_ephemerons_local =
            WorklistLocal::<Ephemeron, 64>::new(&raw mut (*weak_objects).current_ephemerons);
        (*this).next_ephemerons_local = WorklistLocal::<Ephemeron, 64>::new(&raw mut (*weak_objects).next_ephemerons);
        (*this).weak_references_trivial_local =
            WorklistLocal::<HeapObjectAndSlot, 64>::new(&raw mut (*weak_objects).weak_references_trivial);
        (*this).weak_references_non_trivial_local =
            WorklistLocal::<HeapObjectAndSlot, 64>::new(&raw mut (*weak_objects).weak_references_non_trivial);
        (*this).weak_references_non_trivial_unmarked_local =
            WorklistLocal::<HeapObjectAndSlot, 64>::new(&raw mut (*weak_objects).weak_references_non_trivial_unmarked);
        (*this).weak_references_trusted_local =
            WorklistLocal::<TrustedObjectAndSlot, 64>::new(&raw mut (*weak_objects).weak_references_trusted);
        (*this).weak_objects_in_code_local =
            WorklistLocal::<HeapObjectAndCode, 64>::new(&raw mut (*weak_objects).weak_objects_in_code);
        (*this).weak_dispatch_handles_in_code_local =
            WorklistLocal::<DispatchHandleAndCode, 64>::new(&raw mut (*weak_objects).weak_dispatch_handles_in_code);
        (*this).js_weak_refs_local = WorklistLocal::<Tagged<JSWeakRef>, 64>::new(&raw mut (*weak_objects).js_weak_refs);
        (*this).weak_cells_local = WorklistLocal::<Tagged<WeakCell>, 64>::new(&raw mut (*weak_objects).weak_cells);
        (*this).code_flushing_candidates_local =
            WorklistLocal::<Tagged<SharedFunctionInfo>, 64>::new(&raw mut (*weak_objects).code_flushing_candidates);
        (*this).flushed_js_functions_local =
            WorklistLocal::<Tagged<JSFunction>, 64>::new(&raw mut (*weak_objects).flushed_js_functions);
    }

    pub unsafe fn publish(this: *mut Self) {
        WorklistLocal::<Tagged<TransitionArray>, 64>::publish(&raw mut (*this).transition_arrays_local);
        WorklistLocal::<Tagged<EphemeronHashTable>, 64>::publish(&raw mut (*this).ephemeron_hash_tables_local);
        WorklistLocal::<Ephemeron, 64>::publish(&raw mut (*this).current_ephemerons_local);
        WorklistLocal::<Ephemeron, 64>::publish(&raw mut (*this).next_ephemerons_local);
        WorklistLocal::<HeapObjectAndSlot, 64>::publish(&raw mut (*this).weak_references_trivial_local);
        WorklistLocal::<HeapObjectAndSlot, 64>::publish(&raw mut (*this).weak_references_non_trivial_local);
        WorklistLocal::<HeapObjectAndSlot, 64>::publish(&raw mut (*this).weak_references_non_trivial_unmarked_local);
        WorklistLocal::<TrustedObjectAndSlot, 64>::publish(&raw mut (*this).weak_references_trusted_local);
        WorklistLocal::<HeapObjectAndCode, 64>::publish(&raw mut (*this).weak_objects_in_code_local);
        WorklistLocal::<DispatchHandleAndCode, 64>::publish(&raw mut (*this).weak_dispatch_handles_in_code_local);
        WorklistLocal::<Tagged<JSWeakRef>, 64>::publish(&raw mut (*this).js_weak_refs_local);
        WorklistLocal::<Tagged<WeakCell>, 64>::publish(&raw mut (*this).weak_cells_local);
        WorklistLocal::<Tagged<SharedFunctionInfo>, 64>::publish(&raw mut (*this).code_flushing_candidates_local);
        WorklistLocal::<Tagged<JSFunction>, 64>::publish(&raw mut (*this).flushed_js_functions_local);
    }
}

impl WeakObjects {
    pub unsafe fn clear(this: *mut Self) {
        Worklist::<Tagged<TransitionArray>, 64>::clear(&raw mut (*this).transition_arrays);
        Worklist::<Tagged<EphemeronHashTable>, 64>::clear(&raw mut (*this).ephemeron_hash_tables);
        Worklist::<Ephemeron, 64>::clear(&raw mut (*this).current_ephemerons);
        Worklist::<Ephemeron, 64>::clear(&raw mut (*this).next_ephemerons);
        Worklist::<HeapObjectAndSlot, 64>::clear(&raw mut (*this).weak_references_trivial);
        Worklist::<HeapObjectAndSlot, 64>::clear(&raw mut (*this).weak_references_non_trivial);
        Worklist::<HeapObjectAndSlot, 64>::clear(&raw mut (*this).weak_references_non_trivial_unmarked);
        Worklist::<TrustedObjectAndSlot, 64>::clear(&raw mut (*this).weak_references_trusted);
        Worklist::<HeapObjectAndCode, 64>::clear(&raw mut (*this).weak_objects_in_code);
        Worklist::<DispatchHandleAndCode, 64>::clear(&raw mut (*this).weak_dispatch_handles_in_code);
        Worklist::<Tagged<JSWeakRef>, 64>::clear(&raw mut (*this).js_weak_refs);
        Worklist::<Tagged<WeakCell>, 64>::clear(&raw mut (*this).weak_cells);
        Worklist::<Tagged<SharedFunctionInfo>, 64>::clear(&raw mut (*this).code_flushing_candidates);
        Worklist::<Tagged<JSFunction>, 64>::clear(&raw mut (*this).flushed_js_functions);
    }
}
