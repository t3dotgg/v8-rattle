// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/metrics.cc, src/logging/metrics.h
// What libv8.so has in another form than src/logging/metrics.rs, or alone.

use super::*;
use crate::include::v8_metrics::{
    GarbageCollectionFullCycle, GarbageCollectionFullMainThreadBatchedIncrementalMark,
    GarbageCollectionFullMainThreadBatchedIncrementalSweep, GarbageCollectionFullMainThreadIncrementalMark,
    GarbageCollectionFullMainThreadIncrementalSweep, GarbageCollectionYoungCycle, RecorderVtable,
};
use crate::src::heap::gc_tracer::AddMainThreadEvent;

impl DelayedEvent<WasmModuleCompiled> {
    #[inline]
    pub unsafe fn run(this: *mut Self, recorder: *const shared_ptr<Recorder>) {
        Recorder::add_main_thread_event_wasm_module_compiled((*recorder).arrow(), &raw const (*this).event, (*this).id);
    }
}

impl DelayedEvent<WasmModuleInstantiated> {
    #[inline]
    pub unsafe fn run(this: *mut Self, recorder: *const shared_ptr<Recorder>) {
        Recorder::add_main_thread_event_wasm_module_instantiated(
            (*recorder).arrow(),
            &raw const (*this).event,
            (*this).id,
        );
    }
}

impl Recorder {
    #[inline]
    pub unsafe fn add_main_thread_event(
        this: *mut Self,
        event: *const GarbageCollectionFullMainThreadBatchedIncrementalMark,
        id: RecorderContextId,
    ) {
        if (*this).embedder_recorder.to_bool() {
            let object = (*this).embedder_recorder.arrow();
            ((**(object as *const *const RecorderVtable)).add_main_thread_event_3)(object, event, rt::same_bytes(id));
        }
    }

    #[inline]
    pub unsafe fn add_main_thread_event_garbage_collection_full_main_thread_batched_incremental_sweep(
        this: *mut Self,
        event: *const GarbageCollectionFullMainThreadBatchedIncrementalSweep,
        id: RecorderContextId,
    ) {
        if (*this).embedder_recorder.to_bool() {
            let object = (*this).embedder_recorder.arrow();
            ((**(object as *const *const RecorderVtable)).add_main_thread_event_5)(object, event, rt::same_bytes(id));
        }
    }

    #[inline]
    pub unsafe fn add_main_thread_event_garbage_collection_full_cycle(
        this: *mut Self,
        event: *const GarbageCollectionFullCycle,
        id: RecorderContextId,
    ) {
        if (*this).embedder_recorder.to_bool() {
            let object = (*this).embedder_recorder.arrow();
            ((**(object as *const *const RecorderVtable)).add_main_thread_event)(object, event, rt::same_bytes(id));
        }
    }

    #[inline]
    pub unsafe fn add_main_thread_event_garbage_collection_young_cycle(
        this: *mut Self,
        event: *const GarbageCollectionYoungCycle,
        id: RecorderContextId,
    ) {
        if (*this).embedder_recorder.to_bool() {
            let object = (*this).embedder_recorder.arrow();
            ((**(object as *const *const RecorderVtable)).add_main_thread_event_6)(object, event, rt::same_bytes(id));
        }
    }

    #[inline]
    pub unsafe fn add_main_thread_event_wasm_module_compiled(
        this: *mut Self,
        event: *const WasmModuleCompiled,
        id: RecorderContextId,
    ) {
        if (*this).embedder_recorder.to_bool() {
            let object = (*this).embedder_recorder.arrow();
            ((**(object as *const *const RecorderVtable)).add_main_thread_event_8)(object, event, rt::same_bytes(id));
        }
    }

    #[inline]
    pub unsafe fn add_main_thread_event_wasm_module_decoded(
        this: *mut Self,
        event: *const WasmModuleDecoded,
        id: RecorderContextId,
    ) {
        if (*this).embedder_recorder.to_bool() {
            let object = (*this).embedder_recorder.arrow();
            ((**(object as *const *const RecorderVtable)).add_main_thread_event_7)(object, event, rt::same_bytes(id));
        }
    }

    #[inline]
    pub unsafe fn add_main_thread_event_wasm_module_instantiated(
        this: *mut Self,
        event: *const WasmModuleInstantiated,
        id: RecorderContextId,
    ) {
        if (*this).embedder_recorder.to_bool() {
            let object = (*this).embedder_recorder.arrow();
            ((**(object as *const *const RecorderVtable)).add_main_thread_event_9)(object, event, rt::same_bytes(id));
        }
    }
}

rt::forward!(Recorder as AddMainThreadEvent<GarbageCollectionFullMainThreadIncrementalMark, GarbageCollectionFullMainThreadBatchedIncrementalMark>: add_main_thread_event(this: *mut Self, event: *const GarbageCollectionFullMainThreadBatchedIncrementalMark, id: RecorderContextId) = Self::add_main_thread_event);

rt::forward!(Recorder as AddMainThreadEvent<GarbageCollectionFullMainThreadIncrementalSweep, GarbageCollectionFullMainThreadBatchedIncrementalSweep>: add_main_thread_event(this: *mut Self, event: *const GarbageCollectionFullMainThreadBatchedIncrementalSweep, id: RecorderContextId) = Self::add_main_thread_event_garbage_collection_full_main_thread_batched_incremental_sweep);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecorderTaskVtable {
    pub destroy: unsafe extern "C" fn(*mut RecorderTask),
    pub delete: unsafe extern "C" fn(*mut RecorderTask),
    pub run: unsafe extern "C" fn(*mut RecorderTask),
}

unsafe extern "C" fn recorder_task_vtable_destroy(p0: *mut RecorderTask) { RecorderTask::destroy(p0) }

unsafe extern "C" fn recorder_task_vtable_delete(p0: *mut RecorderTask) {
    RecorderTask::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn recorder_task_vtable_run(p0: *mut RecorderTask) { RecorderTask::run(p0) }

pub static RECORDER_TASK_VTABLE: rt::Const<(rt::VTable<RecorderTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RecorderTaskVtable {
        destroy: recorder_task_vtable_destroy,
        delete: recorder_task_vtable_delete,
        run: recorder_task_vtable_run,
    },
},));

impl Recorder {
    pub unsafe fn notify_isolate_disposal(this: *mut Self) {
        if (*this).embedder_recorder.to_bool() {
            let object = (*this).embedder_recorder.arrow();
            ((**(object as *const *const RecorderVtable)).notify_isolate_disposal)(object);
        }
    }
}
