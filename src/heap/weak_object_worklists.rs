// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/weak-object-worklists.cc, src/heap/weak-object-worklists.h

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
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn new() -> Self { Self { heap_object: TaggedHeapObject::new(), code: Tagged::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchHandleAndCode {
    pub dispatch_handle: JSDispatchHandle,
    pub code: Tagged<Code>,
}

impl DispatchHandleAndCode {
    #[inline]
    pub unsafe fn new() -> Self { Self { dispatch_handle: rt::zeroed!(JSDispatchHandle), code: Tagged::new() } }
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
    pub unsafe fn construct(&self) {
        self.transition_arrays.construct();
        self.ephemeron_hash_tables.construct();
        self.current_ephemerons.construct();
        self.next_ephemerons.construct();
        self.weak_references_trivial.construct();
        self.weak_references_non_trivial.construct();
        self.weak_references_non_trivial_unmarked.construct();
        self.weak_references_trusted.construct();
        self.weak_objects_in_code.construct();
        self.weak_dispatch_handles_in_code.construct();
        self.js_weak_refs.construct();
        self.weak_cells.construct();
        self.code_flushing_candidates.construct();
        self.flushed_js_functions.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.flushed_js_functions.destroy();
        self.code_flushing_candidates.destroy();
        self.weak_cells.destroy();
        self.js_weak_refs.destroy();
        self.weak_dispatch_handles_in_code.destroy();
        self.weak_objects_in_code.destroy();
        self.weak_references_trusted.destroy();
        self.weak_references_non_trivial_unmarked.destroy();
        self.weak_references_non_trivial.destroy();
        self.weak_references_trivial.destroy();
        self.next_ephemerons.destroy();
        self.current_ephemerons.destroy();
        self.ephemeron_hash_tables.destroy();
        self.transition_arrays.destroy();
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
    unsafe fn destroy(this: *mut WeakObjectsLocal) { WeakObjectsLocal::destroy(&*this) }
}

impl WeakObjectsLocal {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.flushed_js_functions_local.destroy();
        self.code_flushing_candidates_local.destroy();
        self.weak_cells_local.destroy();
        self.js_weak_refs_local.destroy();
        self.weak_dispatch_handles_in_code_local.destroy();
        self.weak_objects_in_code_local.destroy();
        self.weak_references_trusted_local.destroy();
        self.weak_references_non_trivial_unmarked_local.destroy();
        self.weak_references_non_trivial_local.destroy();
        self.weak_references_trivial_local.destroy();
        self.next_ephemerons_local.destroy();
        self.current_ephemerons_local.destroy();
        self.ephemeron_hash_tables_local.destroy();
        self.transition_arrays_local.destroy();
    }

    pub unsafe fn construct(&self, weak_objects: Ptr<WeakObjects>) {
        self.m().transition_arrays_local = WorklistLocal::new(weak_objects.transition_arrays.p());
        self.m().ephemeron_hash_tables_local = WorklistLocal::new(weak_objects.ephemeron_hash_tables.p());
        self.m().current_ephemerons_local = WorklistLocal::new(weak_objects.current_ephemerons.p());
        self.m().next_ephemerons_local = WorklistLocal::new(weak_objects.next_ephemerons.p());
        self.m().weak_references_trivial_local = WorklistLocal::new(weak_objects.weak_references_trivial.p());
        self.m().weak_references_non_trivial_local = WorklistLocal::new(weak_objects.weak_references_non_trivial.p());
        self.m().weak_references_non_trivial_unmarked_local =
            WorklistLocal::new(weak_objects.weak_references_non_trivial_unmarked.p());
        self.m().weak_references_trusted_local = WorklistLocal::new(weak_objects.weak_references_trusted.p());
        self.m().weak_objects_in_code_local = WorklistLocal::new(weak_objects.weak_objects_in_code.p());
        self.m().weak_dispatch_handles_in_code_local =
            WorklistLocal::new(weak_objects.weak_dispatch_handles_in_code.p());
        self.m().js_weak_refs_local = WorklistLocal::new(weak_objects.js_weak_refs.p());
        self.m().weak_cells_local = WorklistLocal::new(weak_objects.weak_cells.p());
        self.m().code_flushing_candidates_local = WorklistLocal::new(weak_objects.code_flushing_candidates.p());
        self.m().flushed_js_functions_local = WorklistLocal::new(weak_objects.flushed_js_functions.p());
    }

    pub unsafe fn publish(&self) {
        self.transition_arrays_local.publish();
        self.ephemeron_hash_tables_local.publish();
        self.current_ephemerons_local.publish();
        self.next_ephemerons_local.publish();
        self.weak_references_trivial_local.publish();
        self.weak_references_non_trivial_local.publish();
        self.weak_references_non_trivial_unmarked_local.publish();
        self.weak_references_trusted_local.publish();
        self.weak_objects_in_code_local.publish();
        self.weak_dispatch_handles_in_code_local.publish();
        self.js_weak_refs_local.publish();
        self.weak_cells_local.publish();
        self.code_flushing_candidates_local.publish();
        self.flushed_js_functions_local.publish();
    }
}

impl WeakObjects {
    pub unsafe fn clear(&self) {
        self.transition_arrays.clear();
        self.ephemeron_hash_tables.clear();
        self.current_ephemerons.clear();
        self.next_ephemerons.clear();
        self.weak_references_trivial.clear();
        self.weak_references_non_trivial.clear();
        self.weak_references_non_trivial_unmarked.clear();
        self.weak_references_trusted.clear();
        self.weak_objects_in_code.clear();
        self.weak_dispatch_handles_in_code.clear();
        self.js_weak_refs.clear();
        self.weak_cells.clear();
        self.code_flushing_candidates.clear();
        self.flushed_js_functions.clear();
    }
}
