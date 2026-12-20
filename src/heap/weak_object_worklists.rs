// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/weak-object-worklists.cc, src/heap/weak-object-worklists.h

use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::heap::base::worklist::{
    Worklist, Worklist_HeapObjectAndSlot_64, Worklist_HeapObjectAndSlot_64_Local, Worklist_Local,
    Worklist_Tagged_EphemeronHashTable_64, Worklist_Tagged_EphemeronHashTable_64_Local, Worklist_Tagged_JSFunction_64,
    Worklist_Tagged_JSFunction_64_Local, Worklist_Tagged_JSWeakRef_64, Worklist_Tagged_JSWeakRef_64_Local,
    Worklist_Tagged_SharedFunctionInfo_64, Worklist_Tagged_SharedFunctionInfo_64_Local,
    Worklist_Tagged_TransitionArray_64, Worklist_Tagged_TransitionArray_64_Local, Worklist_Tagged_WeakCell_64,
    Worklist_Tagged_WeakCell_64_Local, Worklist_TrustedObjectAndSlot_64, Worklist_TrustedObjectAndSlot_64_Local,
};
use crate::src::objects::code::Code;
use crate::src::objects::compressed_slots::{CompressedHeapObjectSlot, ProtectedMaybeObjectSlot};
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};

impl WeakObjects_Local {
    pub unsafe fn ctor(this: *mut Self, weak_objects: *mut WeakObjects) {
        (*this).transition_arrays_local =
            Worklist_Tagged_TransitionArray_64_Local::new(&raw mut (*weak_objects).transition_arrays);
        (*this).ephemeron_hash_tables_local =
            Worklist_Tagged_EphemeronHashTable_64_Local::new(&raw mut (*weak_objects).ephemeron_hash_tables);
        (*this).current_ephemerons_local =
            Worklist_Local::<Ephemeron, 64>::new(&raw mut (*weak_objects).current_ephemerons);
        (*this).next_ephemerons_local = Worklist_Local::<Ephemeron, 64>::new(&raw mut (*weak_objects).next_ephemerons);
        (*this).weak_references_trivial_local =
            Worklist_HeapObjectAndSlot_64_Local::new(&raw mut (*weak_objects).weak_references_trivial);
        (*this).weak_references_non_trivial_local =
            Worklist_HeapObjectAndSlot_64_Local::new(&raw mut (*weak_objects).weak_references_non_trivial);
        (*this).weak_references_non_trivial_unmarked_local =
            Worklist_HeapObjectAndSlot_64_Local::new(&raw mut (*weak_objects).weak_references_non_trivial_unmarked);
        (*this).weak_references_trusted_local =
            Worklist_TrustedObjectAndSlot_64_Local::new(&raw mut (*weak_objects).weak_references_trusted);
        (*this).weak_objects_in_code_local =
            Worklist_Local::<HeapObjectAndCode, 64>::new(&raw mut (*weak_objects).weak_objects_in_code);
        (*this).weak_dispatch_handles_in_code_local =
            Worklist_Local::<DispatchHandleAndCode, 64>::new(&raw mut (*weak_objects).weak_dispatch_handles_in_code);
        (*this).js_weak_refs_local = Worklist_Tagged_JSWeakRef_64_Local::new(&raw mut (*weak_objects).js_weak_refs);
        (*this).weak_cells_local = Worklist_Tagged_WeakCell_64_Local::new(&raw mut (*weak_objects).weak_cells);
        (*this).code_flushing_candidates_local =
            Worklist_Tagged_SharedFunctionInfo_64_Local::new(&raw mut (*weak_objects).code_flushing_candidates);
        (*this).flushed_js_functions_local =
            Worklist_Tagged_JSFunction_64_Local::new(&raw mut (*weak_objects).flushed_js_functions);
    }

    pub unsafe fn Publish(this: *mut Self) {
        Worklist_Tagged_TransitionArray_64_Local::Publish(&raw mut (*this).transition_arrays_local);
        Worklist_Tagged_EphemeronHashTable_64_Local::Publish(&raw mut (*this).ephemeron_hash_tables_local);
        Worklist_Local::<Ephemeron, 64>::Publish(&raw mut (*this).current_ephemerons_local);
        Worklist_Local::<Ephemeron, 64>::Publish(&raw mut (*this).next_ephemerons_local);
        Worklist_HeapObjectAndSlot_64_Local::Publish(&raw mut (*this).weak_references_trivial_local);
        Worklist_HeapObjectAndSlot_64_Local::Publish(&raw mut (*this).weak_references_non_trivial_local);
        Worklist_HeapObjectAndSlot_64_Local::Publish(&raw mut (*this).weak_references_non_trivial_unmarked_local);
        Worklist_TrustedObjectAndSlot_64_Local::Publish(&raw mut (*this).weak_references_trusted_local);
        Worklist_Local::<HeapObjectAndCode, 64>::Publish(&raw mut (*this).weak_objects_in_code_local);
        Worklist_Local::<DispatchHandleAndCode, 64>::Publish(&raw mut (*this).weak_dispatch_handles_in_code_local);
        Worklist_Tagged_JSWeakRef_64_Local::Publish(&raw mut (*this).js_weak_refs_local);
        Worklist_Tagged_WeakCell_64_Local::Publish(&raw mut (*this).weak_cells_local);
        Worklist_Tagged_SharedFunctionInfo_64_Local::Publish(&raw mut (*this).code_flushing_candidates_local);
        Worklist_Tagged_JSFunction_64_Local::Publish(&raw mut (*this).flushed_js_functions_local);
    }
}

impl WeakObjects {
    pub unsafe fn Clear(this: *mut Self) {
        Worklist_Tagged_TransitionArray_64::Clear(&raw mut (*this).transition_arrays);
        Worklist_Tagged_EphemeronHashTable_64::Clear(&raw mut (*this).ephemeron_hash_tables);
        Worklist::<Ephemeron, 64>::Clear(&raw mut (*this).current_ephemerons);
        Worklist::<Ephemeron, 64>::Clear(&raw mut (*this).next_ephemerons);
        Worklist_HeapObjectAndSlot_64::Clear(&raw mut (*this).weak_references_trivial);
        Worklist_HeapObjectAndSlot_64::Clear(&raw mut (*this).weak_references_non_trivial);
        Worklist_HeapObjectAndSlot_64::Clear(&raw mut (*this).weak_references_non_trivial_unmarked);
        Worklist_TrustedObjectAndSlot_64::Clear(&raw mut (*this).weak_references_trusted);
        Worklist::<HeapObjectAndCode, 64>::Clear(&raw mut (*this).weak_objects_in_code);
        Worklist::<DispatchHandleAndCode, 64>::Clear(&raw mut (*this).weak_dispatch_handles_in_code);
        Worklist_Tagged_JSWeakRef_64::Clear(&raw mut (*this).js_weak_refs);
        Worklist_Tagged_WeakCell_64::Clear(&raw mut (*this).weak_cells);
        Worklist_Tagged_SharedFunctionInfo_64::Clear(&raw mut (*this).code_flushing_candidates);
        Worklist_Tagged_JSFunction_64::Clear(&raw mut (*this).flushed_js_functions);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ephemeron {
    pub key: Tagged_HeapObject,
    pub value: Tagged_HeapObject,
}

impl Ephemeron {
    #[inline]
    pub unsafe fn new() -> Self { Self { key: Tagged_HeapObject::new(), value: Tagged_HeapObject::new() } }
}

/// SlotType will be HeapObjectSlot, which is defined in "globals.h" as an
/// incomplete type. Its definition depends on whether pointer compression
/// is used. It needs to be defined before this type is used.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectAndSlotPOD<TSlotType> {
    pub heap_object: Tagged_HeapObject,
    pub slot: TSlotType,
}

impl HeapObjectAndSlotPOD<CompressedHeapObjectSlot> {
    #[inline]
    pub unsafe fn detail_new_fd84e() -> Self {
        Self { heap_object: Tagged_HeapObject::new(), slot: CompressedHeapObjectSlot::new() }
    }
}

impl HeapObjectAndSlotPOD<ProtectedMaybeObjectSlot> {
    #[inline]
    pub unsafe fn detail_new_32289() -> Self {
        Self { heap_object: Tagged_HeapObject::new(), slot: ProtectedMaybeObjectSlot::new() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectAndCode {
    pub heap_object: Tagged_HeapObject,
    pub code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
}

impl HeapObjectAndCode {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { heap_object: Tagged_HeapObject::new(), code: internal_Tagged_c3d49::<Code, Tagged_HeapObject>::new() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchHandleAndCode {
    pub dispatch_handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
    pub code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
}

impl DispatchHandleAndCode {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            dispatch_handle: rt::zeroed!(StrongAlias<JSDispatchHandleAliasTag, u32>),
            code: internal_Tagged_c3d49::<Code, Tagged_HeapObject>::new(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakObjects {
    pub transition_arrays: Worklist_Tagged_TransitionArray_64,
    pub ephemeron_hash_tables: Worklist_Tagged_EphemeronHashTable_64,
    pub current_ephemerons: Worklist<Ephemeron, 64>,
    pub next_ephemerons: Worklist<Ephemeron, 64>,
    pub weak_references_trivial: Worklist_HeapObjectAndSlot_64,
    pub weak_references_non_trivial: Worklist_HeapObjectAndSlot_64,
    pub weak_references_non_trivial_unmarked: Worklist_HeapObjectAndSlot_64,
    pub weak_references_trusted: Worklist_TrustedObjectAndSlot_64,
    pub weak_objects_in_code: Worklist<HeapObjectAndCode, 64>,
    pub weak_dispatch_handles_in_code: Worklist<DispatchHandleAndCode, 64>,
    pub js_weak_refs: Worklist_Tagged_JSWeakRef_64,
    pub weak_cells: Worklist_Tagged_WeakCell_64,
    pub code_flushing_candidates: Worklist_Tagged_SharedFunctionInfo_64,
    pub flushed_js_functions: Worklist_Tagged_JSFunction_64,
}

impl WeakObjects {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Worklist_Tagged_TransitionArray_64::ctor(&raw mut (*this).transition_arrays);
        Worklist_Tagged_EphemeronHashTable_64::ctor(&raw mut (*this).ephemeron_hash_tables);
        Worklist::<Ephemeron, 64>::ctor(&raw mut (*this).current_ephemerons);
        Worklist::<Ephemeron, 64>::ctor(&raw mut (*this).next_ephemerons);
        Worklist_HeapObjectAndSlot_64::ctor(&raw mut (*this).weak_references_trivial);
        Worklist_HeapObjectAndSlot_64::ctor(&raw mut (*this).weak_references_non_trivial);
        Worklist_HeapObjectAndSlot_64::ctor(&raw mut (*this).weak_references_non_trivial_unmarked);
        Worklist_TrustedObjectAndSlot_64::ctor(&raw mut (*this).weak_references_trusted);
        Worklist::<HeapObjectAndCode, 64>::ctor(&raw mut (*this).weak_objects_in_code);
        Worklist::<DispatchHandleAndCode, 64>::ctor(&raw mut (*this).weak_dispatch_handles_in_code);
        Worklist_Tagged_JSWeakRef_64::ctor(&raw mut (*this).js_weak_refs);
        Worklist_Tagged_WeakCell_64::ctor(&raw mut (*this).weak_cells);
        Worklist_Tagged_SharedFunctionInfo_64::ctor(&raw mut (*this).code_flushing_candidates);
        Worklist_Tagged_JSFunction_64::ctor(&raw mut (*this).flushed_js_functions);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Worklist_Tagged_JSFunction_64::dtor(&raw mut (*this).flushed_js_functions);
        Worklist_Tagged_SharedFunctionInfo_64::dtor(&raw mut (*this).code_flushing_candidates);
        Worklist_Tagged_WeakCell_64::dtor(&raw mut (*this).weak_cells);
        Worklist_Tagged_JSWeakRef_64::dtor(&raw mut (*this).js_weak_refs);
        Worklist::<DispatchHandleAndCode, 64>::dtor(&raw mut (*this).weak_dispatch_handles_in_code);
        Worklist::<HeapObjectAndCode, 64>::dtor(&raw mut (*this).weak_objects_in_code);
        Worklist_TrustedObjectAndSlot_64::dtor(&raw mut (*this).weak_references_trusted);
        Worklist_HeapObjectAndSlot_64::dtor(&raw mut (*this).weak_references_non_trivial_unmarked);
        Worklist_HeapObjectAndSlot_64::dtor(&raw mut (*this).weak_references_non_trivial);
        Worklist_HeapObjectAndSlot_64::dtor(&raw mut (*this).weak_references_trivial);
        Worklist::<Ephemeron, 64>::dtor(&raw mut (*this).next_ephemerons);
        Worklist::<Ephemeron, 64>::dtor(&raw mut (*this).current_ephemerons);
        Worklist_Tagged_EphemeronHashTable_64::dtor(&raw mut (*this).ephemeron_hash_tables);
        Worklist_Tagged_TransitionArray_64::dtor(&raw mut (*this).transition_arrays);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakObjects_Local {
    pub transition_arrays_local: Worklist_Tagged_TransitionArray_64_Local,
    pub ephemeron_hash_tables_local: Worklist_Tagged_EphemeronHashTable_64_Local,
    pub current_ephemerons_local: Worklist_Local<Ephemeron, 64>,
    pub next_ephemerons_local: Worklist_Local<Ephemeron, 64>,
    pub weak_references_trivial_local: Worklist_HeapObjectAndSlot_64_Local,
    pub weak_references_non_trivial_local: Worklist_HeapObjectAndSlot_64_Local,
    pub weak_references_non_trivial_unmarked_local: Worklist_HeapObjectAndSlot_64_Local,
    pub weak_references_trusted_local: Worklist_TrustedObjectAndSlot_64_Local,
    pub weak_objects_in_code_local: Worklist_Local<HeapObjectAndCode, 64>,
    pub weak_dispatch_handles_in_code_local: Worklist_Local<DispatchHandleAndCode, 64>,
    pub js_weak_refs_local: Worklist_Tagged_JSWeakRef_64_Local,
    pub weak_cells_local: Worklist_Tagged_WeakCell_64_Local,
    pub code_flushing_candidates_local: Worklist_Tagged_SharedFunctionInfo_64_Local,
    pub flushed_js_functions_local: Worklist_Tagged_JSFunction_64_Local,
}

impl rt::Destroy for WeakObjects_Local {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakObjects_Local) { WeakObjects_Local::dtor(this) }
}

impl WeakObjects_Local {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Worklist_Tagged_JSFunction_64_Local::dtor(&raw mut (*this).flushed_js_functions_local);
        Worklist_Tagged_SharedFunctionInfo_64_Local::dtor(&raw mut (*this).code_flushing_candidates_local);
        Worklist_Tagged_WeakCell_64_Local::dtor(&raw mut (*this).weak_cells_local);
        Worklist_Tagged_JSWeakRef_64_Local::dtor(&raw mut (*this).js_weak_refs_local);
        Worklist_Local::<DispatchHandleAndCode, 64>::dtor(&raw mut (*this).weak_dispatch_handles_in_code_local);
        Worklist_Local::<HeapObjectAndCode, 64>::dtor(&raw mut (*this).weak_objects_in_code_local);
        Worklist_TrustedObjectAndSlot_64_Local::dtor(&raw mut (*this).weak_references_trusted_local);
        Worklist_HeapObjectAndSlot_64_Local::dtor(&raw mut (*this).weak_references_non_trivial_unmarked_local);
        Worklist_HeapObjectAndSlot_64_Local::dtor(&raw mut (*this).weak_references_non_trivial_local);
        Worklist_HeapObjectAndSlot_64_Local::dtor(&raw mut (*this).weak_references_trivial_local);
        Worklist_Local::<Ephemeron, 64>::dtor(&raw mut (*this).next_ephemerons_local);
        Worklist_Local::<Ephemeron, 64>::dtor(&raw mut (*this).current_ephemerons_local);
        Worklist_Tagged_EphemeronHashTable_64_Local::dtor(&raw mut (*this).ephemeron_hash_tables_local);
        Worklist_Tagged_TransitionArray_64_Local::dtor(&raw mut (*this).transition_arrays_local);
    }
}
